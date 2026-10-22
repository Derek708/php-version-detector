import { invoke } from "@tauri-apps/api/core";
import "./styles.css";

const form = document.querySelector("#inspect-form");
const input = document.querySelector("#target-url");
const button = document.querySelector("#inspect-button");
const notice = document.querySelector("#notice");
const emptyState = document.querySelector("#empty-state");
const results = document.querySelector("#results");

function write(selector, value) {
  document.querySelector(selector).textContent = value;
}

function formatMs(value) {
  return Math.round(value) + " ms";
}

function setBusy(isBusy) {
  button.disabled = isBusy;
  button.classList.toggle("is-loading", isBusy);
  input.disabled = isBusy;
}

function showNotice(message) {
  notice.hidden = false;
  notice.textContent = message;
}

function addText(parent, tag, value, className = "") {
  const element = document.createElement(tag);
  if (className) element.className = className;
  element.textContent = value;
  parent.append(element);
  return element;
}

function renderEvidence(evidence) {
  const list = document.querySelector("#evidence-list");
  list.replaceChildren();
  if (evidence.length === 0) {
    addText(list, "li", "No se ha recibido una señal pública que permita atribuir una versión de PHP.", "muted-item");
    return;
  }
  for (const item of evidence) {
    const li = document.createElement("li");
    addText(li, "span", item.strength, "evidence-strength");
    addText(li, "strong", item.kind);
    addText(li, "p", item.detail);
    list.append(li);
  }
}

function renderTiming(transaction) {
  const list = document.querySelector("#timing-list");
  list.replaceChildren();
  const values = [
    ["Resolución DNS", formatMs(transaction.dnsMs)],
    ["Petición", formatMs(transaction.totalMs)],
    ["Contenido leído", transaction.bodyBytesDisplayed.toLocaleString("es-ES") + " bytes"],
    ["Tipo", transaction.contentType || "No indicado"],
  ];
  for (const [label, value] of values) {
    const row = document.createElement("div");
    addText(row, "dt", label);
    addText(row, "dd", value);
    list.append(row);
  }
}

function makeDetails(summary, content) {
  const details = document.createElement("details");
  const title = document.createElement("summary");
  title.textContent = summary;
  details.append(title);
  const pre = document.createElement("pre");
  const code = document.createElement("code");
  code.textContent = content;
  pre.append(code);
  details.append(pre);
  return details;
}

function renderTransactions(label, transactions) {
  const group = document.createElement("section");
  group.className = "request-group";
  addText(group, "h3", label);
  transactions.forEach((transaction, index) => {
    const row = document.createElement("article");
    row.className = "request-row";
    const heading = document.createElement("div");
    addText(heading, "strong", transaction.method + " · petición " + (index + 1));
    addText(heading, "span", transaction.statusCode ? "HTTP " + transaction.statusCode : "Sin respuesta", "status");
    row.append(heading);
    addText(row, "p", transaction.url, "request-url");
    const lines = transaction.responseHeadersRaw.concat([
      "",
      "IP pública validada: " + (transaction.resolvedIps.join(", ") || "—"),
      "DNS: " + formatMs(transaction.dnsMs) + " · Petición: " + formatMs(transaction.totalMs),
    ]);
    if (transaction.error) lines.push("Incidencia: " + transaction.error);
    row.append(makeDetails("Ver cabeceras y datos técnicos", lines.join("\n")));
    group.append(row);
  });
  return group;
}

function renderTrace(data) {
  const trace = document.querySelector("#request-trace");
  trace.replaceChildren(
    renderTransactions("Cabeceras (HEAD)", data.head.transactions),
    renderTransactions("Muestra de contenido (GET)", data.get.transactions),
  );
  const content = document.createElement("section");
  content.className = "request-group";
  addText(content, "h3", "Contenido examinado");
  addText(
    content,
    "p",
    data.terminal.bodyTruncated
      ? "Muestra limitada a " + data.terminal.bodyBytesDisplayed.toLocaleString("es-ES") + " bytes por seguridad."
      : data.terminal.bodyBytesDisplayed.toLocaleString("es-ES") + " bytes recibidos.",
    "request-url",
  );
  content.append(makeDetails("Ver contenido recibido", data.terminal.bodySample || "No se recibió contenido."));
  trace.append(content);
}

function renderResult(data) {
  const detection = data.detection;
  const terminal = data.terminal;
  write("#verdict-title", detection.version ? "PHP " + detection.version : "Sin versión confirmable");
  write("#verdict-summary", detection.summary);
  const confidence = document.querySelector("#confidence");
  confidence.textContent = "Confianza " + detection.confidence;
  confidence.className = "confidence confidence-" + detection.confidence.toLowerCase().replaceAll(" ", "-");
  write("#final-url", data.finalUrl);
  write("#http-status", terminal.statusCode ? "HTTP " + terminal.statusCode : "Sin respuesta");
  write("#elapsed-time", formatMs(data.elapsedMs));
  renderEvidence(detection.evidence);
  renderTiming(terminal);
  renderTrace(data);
  emptyState.hidden = true;
  results.hidden = false;
}

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  notice.hidden = true;
  if (!form.reportValidity()) return;
  setBusy(true);
  try {
    const data = await invoke("inspect_url", { input: input.value.trim() });
    renderResult(data);
  } catch (error) {
    const message = typeof error === "string" ? error : error && typeof error.message === "string" ? error.message : "No se pudo completar la inspección.";
    showNotice(message);
  } finally {
    setBusy(false);
  }
});
