use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    time::Instant,
};

use futures_util::StreamExt;
use once_cell::sync::Lazy;
use regex::Regex;
use reqwest::{
    header::{HeaderMap, ACCEPT, RANGE, USER_AGENT},
    redirect::Policy,
    Client, Method, StatusCode,
};
use serde::Serialize;
use tauri::Manager;
use tokio::{net::lookup_host, time::Duration};
use url::Url;

const MAX_URL_LENGTH: usize = 2048;
const MAX_REDIRECTS: usize = 5;
const BODY_LIMIT: usize = 262_144;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(4);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(12);
const APP_USER_AGENT: &str = "PHP-Version-Detector-Desktop/1.0";

static PHP_HEADER: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)\bPHP/?\s*([0-9]+\.[0-9]+(?:\.[0-9]+)?)").expect("valid regex"));
static PHP_BODY_PATTERNS: Lazy<Vec<Regex>> = Lazy::new(|| {
    vec![
        Regex::new(r#"(?i)<meta[^>]+name\s*=\s*["']generator["'][^>]+content\s*=\s*["'][^"']*PHP\s*/?\s*([0-9]+\.[0-9]+(?:\.[0-9]+)?)"#).expect("valid regex"),
        Regex::new(r"(?i)PHP\s+Version\s*(?:<[^>]*>\s*)*([0-9]+\.[0-9]+(?:\.[0-9]+)?)").expect("valid regex"),
        Regex::new(r"(?i)\bPHP/?\s*([0-9]+\.[0-9]+\.[0-9]+)\b").expect("valid regex"),
    ]
});

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AppError {
    message: String,
}

impl AppError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Inspection {
    final_url: String,
    elapsed_ms: f64,
    head: Flow,
    get: Flow,
    terminal: Transaction,
    detection: Detection,
}

#[derive(Serialize)]
struct Flow {
    final_url: String,
    transactions: Vec<Transaction>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Transaction {
    method: String,
    url: String,
    resolved_ips: Vec<String>,
    status_code: u16,
    response_headers_raw: Vec<String>,
    content_type: Option<String>,
    dns_ms: f64,
    total_ms: f64,
    body_sample: String,
    body_bytes_displayed: usize,
    body_truncated: bool,
    error: Option<String>,
}

#[derive(Serialize)]
struct Detection {
    status: String,
    version: Option<String>,
    confidence: String,
    summary: String,
    evidence: Vec<Evidence>,
}

#[derive(Serialize)]
struct Evidence {
    kind: String,
    detail: String,
    strength: String,
}

struct Target {
    url: Url,
    host: String,
    port: u16,
    ips: Vec<IpAddr>,
    dns_ms: f64,
}

#[tauri::command]
async fn inspect_url(input: String) -> Result<Inspection, AppError> {
    let started = Instant::now();
    let head = follow(input, Method::HEAD).await?;
    let get = follow(head.final_url.clone(), Method::GET).await?;
    let terminal = get
        .transactions
        .last()
        .cloned()
        .or_else(|| head.transactions.last().cloned())
        .ok_or_else(|| AppError::new("No se ha podido realizar ninguna petición."))?;
    let mut candidates: Vec<&Transaction> = get.transactions.iter().rev().collect();
    candidates.extend(head.transactions.iter().rev());
    let detection = detect_version(&candidates);

    Ok(Inspection {
        final_url: get.final_url.clone(),
        elapsed_ms: millis(started),
        head,
        get,
        terminal,
        detection,
    })
}

async fn follow(input: String, method: Method) -> Result<Flow, AppError> {
    let mut current_url = input;
    let mut transactions = Vec::new();

    for hop in 0..=MAX_REDIRECTS {
        let target = validate_and_resolve(&current_url).await?;
        let transaction = request(&target, method.clone()).await;
        let location = transaction
            .response_headers_raw
            .iter()
            .find_map(|line| line.split_once(':'))
            .filter(|(name, _)| name.eq_ignore_ascii_case("location"))
            .map(|(_, value)| value.trim().to_owned());
        let is_redirect = is_redirect(transaction.status_code);
        current_url = target.url.to_string();
        transactions.push(transaction);

        if !is_redirect || location.is_none() {
            return Ok(Flow {
                final_url: current_url,
                transactions,
            });
        }
        if hop == MAX_REDIRECTS {
            return Err(AppError::new("La URL ha superado el límite de cinco redirecciones."));
        }
        current_url = target
            .url
            .join(&location.expect("checked above"))
            .map_err(|_| AppError::new("El servidor ha enviado una redirección no válida."))?
            .to_string();
    }

    Err(AppError::new("No se pudo completar la cadena de redirecciones."))
}

async fn validate_and_resolve(input: &str) -> Result<Target, AppError> {
    if input.trim().is_empty() || input.len() > MAX_URL_LENGTH || input.chars().any(char::is_control) {
        return Err(AppError::new("Introduce una URL HTTP o HTTPS válida, sin caracteres de control."));
    }

    let url = Url::parse(input.trim())
        .map_err(|_| AppError::new("La URL no es válida. Incluye protocolo y dominio."))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(AppError::new("Solo se aceptan direcciones HTTP y HTTPS."));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(AppError::new("No se admiten credenciales dentro de la URL."));
    }
    if url.fragment().is_some() {
        return Err(AppError::new("La URL no debe incluir un fragmento #."));
    }

    let host = url
        .host_str()
        .ok_or_else(|| AppError::new("La URL debe incluir un dominio o una IP pública."))?
        .trim_end_matches('.')
        .to_ascii_lowercase();
    let port = url.port_or_known_default().ok_or_else(|| AppError::new("No se pudo determinar el puerto de la URL."))?;
    if !matches!(port, 80 | 443) {
        return Err(AppError::new("Por seguridad, solo están permitidos los puertos 80 y 443."));
    }

    let dns_started = Instant::now();
    let addrs: Vec<SocketAddr> = if let Ok(ip) = host.parse::<IpAddr>() {
        vec![SocketAddr::new(ip, port)]
    } else {
        lookup_host((host.as_str(), port))
            .await
            .map_err(|_| AppError::new("No se ha podido resolver el dominio."))?
            .collect()
    };
    let dns_ms = millis(dns_started);
    if addrs.is_empty() {
        return Err(AppError::new("El dominio no ha devuelto direcciones públicas."));
    }

    let mut ips = Vec::new();
    for address in addrs {
        if !is_public_ip(address.ip()) {
            return Err(AppError::new(
                "La URL apunta a una dirección privada, reservada o no enrutable.",
            ));
        }
        if !ips.contains(&address.ip()) {
            ips.push(address.ip());
        }
    }

    Ok(Target {
        url,
        host,
        port,
        ips,
        dns_ms,
    })
}

async fn request(target: &Target, method: Method) -> Transaction {
    let started = Instant::now();
    let socket_addrs: Vec<SocketAddr> = target
        .ips
        .iter()
        .map(|ip| SocketAddr::new(*ip, target.port))
        .collect();
    let client = Client::builder()
        .redirect(Policy::none())
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(REQUEST_TIMEOUT)
        .no_proxy()
        .resolve_to_addrs(&target.host, &socket_addrs)
        .user_agent(APP_USER_AGENT)
        .build();

    let result = async {
        let client = client.map_err(|_| AppError::new("No se pudo preparar la conexión segura."))?;
        let mut builder = client
            .request(method.clone(), target.url.clone())
            .header(ACCEPT, "text/html,application/xhtml+xml,text/plain;q=0.8,*/*;q=0.1")
            .header(USER_AGENT, APP_USER_AGENT);
        if method == Method::GET {
            builder = builder.header(RANGE, format!("bytes=0-{}", BODY_LIMIT - 1));
        }
        let response = builder
            .send()
            .await
            .map_err(|error| AppError::new(network_error(&error)))?;
        Ok::<_, AppError>(response)
    }
    .await;

    match result {
        Ok(response) => transaction_from_response(target, method, response, started).await,
        Err(error) => failed_transaction(target, method, started, error.message),
    }
}

async fn transaction_from_response(
    target: &Target,
    method: Method,
    response: reqwest::Response,
    started: Instant,
) -> Transaction {
    let status = response.status().as_u16();
    let headers = format_headers(response.headers());
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let advertised_size = response.content_length();
    let mut body = Vec::new();
    let mut truncated = false;

    if method == Method::GET && is_textual_content(content_type.as_deref()) {
        let mut stream = response.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let Ok(chunk) = chunk else {
                break;
            };
            let remaining = BODY_LIMIT.saturating_sub(body.len());
            if remaining == 0 {
                truncated = true;
                break;
            }
            let take = remaining.min(chunk.len());
            body.extend_from_slice(&chunk[..take]);
            if take < chunk.len() {
                truncated = true;
                break;
            }
        }
        if advertised_size.is_some_and(|size| size as usize > BODY_LIMIT) {
            truncated = true;
        }
    }

    Transaction {
        method: method.to_string(),
        url: target.url.to_string(),
        resolved_ips: target.ips.iter().map(ToString::to_string).collect(),
        status_code: status,
        response_headers_raw: headers,
        content_type,
        dns_ms: target.dns_ms,
        total_ms: millis(started),
        body_sample: String::from_utf8_lossy(&body).into_owned(),
        body_bytes_displayed: body.len(),
        body_truncated: truncated,
        error: None,
    }
}

fn is_textual_content(content_type: Option<&str>) -> bool {
    let Some(content_type) = content_type else {
        return true;
    };
    let mime = content_type.split(';').next().unwrap_or_default().trim().to_ascii_lowercase();
    mime.starts_with("text/")
        || matches!(mime.as_str(), "application/json" | "application/xml" | "application/javascript")
        || mime.ends_with("+json")
        || mime.ends_with("+xml")
}

fn failed_transaction(target: &Target, method: Method, started: Instant, error: String) -> Transaction {
    Transaction {
        method: method.to_string(),
        url: target.url.to_string(),
        resolved_ips: target.ips.iter().map(ToString::to_string).collect(),
        status_code: 0,
        response_headers_raw: Vec::new(),
        content_type: None,
        dns_ms: target.dns_ms,
        total_ms: millis(started),
        body_sample: String::new(),
        body_bytes_displayed: 0,
        body_truncated: false,
        error: Some(error),
    }
}

fn detect_version(transactions: &[&Transaction]) -> Detection {
    let mut evidence = Vec::new();
    for transaction in transactions {
        let headers = lower_headers(&transaction.response_headers_raw);
        if let Some(values) = headers.get("x-powered-by") {
            for value in values {
                if let Some(captures) = PHP_HEADER.captures(value) {
                    let version = captures[1].to_owned();
                    evidence.push(Evidence {
                        kind: "Cabecera HTTP".into(),
                        detail: format!("{} {} · X-Powered-By: {value}", transaction.method, transaction.url),
                        strength: "Directa".into(),
                    });
                    return Detection {
                        status: "detectada".into(),
                        version: Some(version),
                        confidence: "Alta".into(),
                        summary: "La versión fue expuesta directamente por el servidor.".into(),
                        evidence,
                    };
                }
                if value.to_ascii_lowercase().contains("php") {
                    evidence.push(Evidence {
                        kind: "Cabecera HTTP".into(),
                        detail: format!("{} {} · X-Powered-By: {value}", transaction.method, transaction.url),
                        strength: "Indicativa".into(),
                    });
                }
            }
        }
    }

    for transaction in transactions {
        for pattern in PHP_BODY_PATTERNS.iter() {
            if let Some(captures) = pattern.captures(&transaction.body_sample) {
                let version = captures[1].to_owned();
                evidence.push(Evidence {
                    kind: "Contenido de la respuesta".into(),
                    detail: format!("{} {} · referencia a PHP {version}.", transaction.method, transaction.url),
                    strength: "Indirecta".into(),
                });
                return Detection {
                    status: "posible".into(),
                    version: Some(version),
                    confidence: "Media".into(),
                    summary: "La versión aparece en el contenido; podría ser texto publicado y no la configuración activa.".into(),
                    evidence,
                };
            }
        }
    }

    if !evidence.is_empty() {
        return Detection {
            status: "detectado_sin_version".into(),
            version: None,
            confidence: "Media".into(),
            summary: "PHP parece estar presente, pero el servidor no ha publicado su versión.".into(),
            evidence,
        };
    }

    Detection {
        status: "sin_evidencia".into(),
        version: None,
        confidence: "No disponible".into(),
        summary: "No se encontró evidencia pública suficiente para atribuir una versión de PHP.".into(),
        evidence,
    }
}

fn format_headers(headers: &HeaderMap) -> Vec<String> {
    headers
        .iter()
        .filter_map(|(name, value)| value.to_str().ok().map(|value| format!("{}: {value}", name.as_str())))
        .collect()
}

fn lower_headers(lines: &[String]) -> HashMap<String, Vec<String>> {
    let mut headers = HashMap::new();
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            headers
                .entry(name.trim().to_ascii_lowercase())
                .or_insert_with(Vec::new)
                .push(value.trim().to_owned());
        }
    }
    headers
}

fn is_redirect(status: u16) -> bool {
    matches!(
        StatusCode::from_u16(status),
        Ok(StatusCode::MOVED_PERMANENTLY | StatusCode::FOUND | StatusCode::SEE_OTHER | StatusCode::TEMPORARY_REDIRECT | StatusCode::PERMANENT_REDIRECT)
    )
}

fn is_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => is_public_v6(ip),
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !matches!(a, 0 | 10 | 127 | 224..=255)
        && !(a == 100 && (64..=127).contains(&b))
        && !(a == 169 && b == 254)
        && !(a == 172 && (16..=31).contains(&b))
        && !(a == 192 && b == 168)
        && !(a == 192 && b == 0)
        && !(a == 192 && b == 0 && c == 2)
        && !(a == 192 && b == 31 && c == 196)
        && !(a == 192 && b == 52 && c == 193)
        && !(a == 192 && b == 88 && c == 99)
        && !(a == 198 && (b == 18 || b == 19))
        && !(a == 198 && b == 51 && c == 100)
        && !(a == 203 && b == 0 && c == 113)
        && !(a == 192 && b == 175 && c == 48)
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    let segments = ip.segments();
    !ip.is_unspecified()
        && !ip.is_loopback()
        && !ip.is_multicast()
        && !(segments[0] & 0xfe00 == 0xfc00) // fc00::/7 unique local
        && !(segments[0] & 0xffc0 == 0xfe80) // fe80::/10 link-local
        && !(segments[0] == 0x2001 && segments[1] == 0x0db8) // documentation
        && !(segments[..6].iter().all(|segment| *segment == 0)) // IPv4-compatible
        && !(segments[..5].iter().all(|segment| *segment == 0) && segments[5] == 0xffff) // IPv4-mapped
}

fn network_error(error: &reqwest::Error) -> String {
    if error.is_timeout() {
        "La petición ha superado el tiempo máximo de 12 segundos.".into()
    } else if error.is_connect() {
        "No se pudo establecer una conexión TLS/HTTP segura con el destino.".into()
    } else {
        "La petición remota ha fallado antes de completar una respuesta.".into()
    }
}

fn millis(started: Instant) -> f64 {
    started.elapsed().as_secs_f64() * 1000.0
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![inspect_url])
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                window.show().ok();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running PHP Version Detector");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_non_public_ipv4_ranges() {
        for address in ["127.0.0.1", "10.0.0.1", "100.64.0.1", "169.254.169.254", "192.0.0.9", "192.0.2.1", "224.0.0.1"] {
            assert!(!is_public_ip(address.parse().unwrap()), "{address} must be blocked");
        }
        assert!(is_public_ip("8.8.8.8".parse().unwrap()));
    }

    #[test]
    fn blocks_non_public_ipv6_ranges() {
        for address in ["::1", "fc00::1", "fe80::1", "2001:db8::1", "::ffff:127.0.0.1"] {
            assert!(!is_public_ip(address.parse().unwrap()), "{address} must be blocked");
        }
    }

    #[test]
    fn trusts_direct_php_header_only() {
        let transaction = Transaction {
            method: "HEAD".into(),
            url: "https://example.test/".into(),
            resolved_ips: vec!["8.8.8.8".into()],
            status_code: 200,
            response_headers_raw: vec!["x-powered-by: PHP/8.3.9".into()],
            content_type: None,
            dns_ms: 0.0,
            total_ms: 0.0,
            body_sample: String::new(),
            body_bytes_displayed: 0,
            body_truncated: false,
            error: None,
        };
        let detection = detect_version(&[&transaction]);
        assert_eq!(detection.version.as_deref(), Some("8.3.9"));
        assert_eq!(detection.confidence, "Alta");
    }

    #[test]
    fn refuses_to_read_binary_responses() {
        assert!(!is_textual_content(Some("image/png")));
        assert!(is_textual_content(Some("text/html; charset=utf-8")));
        assert!(is_textual_content(None));
    }
}
