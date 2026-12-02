# Graph Report - .  (2026-12-02)

## Corpus Check
- 8 files · ~0 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 83 nodes · 118 edges · 11 communities (10 shown, 1 thin omitted)
- Extraction: 99% EXTRACTED · 1% INFERRED · 0% AMBIGUOUS · INFERRED: 1 edges (avg confidence: 0.8)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- [[_COMMUNITY_Propósito de la aplicación|Propósito de la aplicación]]
- [[_COMMUNITY_Interfaz de resultados|Interfaz de resultados]]
- [[_COMMUNITY_Modelos de red|Modelos de red]]
- [[_COMMUNITY_Seguridad de solicitudes|Seguridad de solicitudes]]
- [[_COMMUNITY_Detalle de transacciones|Detalle de transacciones]]
- [[_COMMUNITY_Cálculo del veredicto|Cálculo del veredicto]]
- [[_COMMUNITY_Validación de redirecciones|Validación de redirecciones]]
- [[_COMMUNITY_Arranque de la aplicación|Arranque de la aplicación]]
- [[_COMMUNITY_Publicación de versiones|Publicación de versiones]]

## God Nodes (most connected - your core abstractions)
1. `PHP Version Detector` - 12 edges
2. `renderResult()` - 6 edges
3. `follow()` - 6 edges
4. `request()` - 6 edges
5. `transaction_from_response()` - 6 edges
6. `addText()` - 5 edges
7. `renderTrace()` - 5 edges
8. `inspect_url()` - 5 edges
9. `validate_and_resolve()` - 5 edges
10. `detect_version()` - 5 edges

## Surprising Connections (you probably didn't know these)
- `Private Security Reporting` --conceptually_related_to--> `PHP Version Detector`  [EXTRACTED]
  SECURITY.md → README.md
- `Local HTTP Inspector` --references--> `PHP Version Detector`  [EXTRACTED]
  index.html → README.md
- `Evidence Reliability Ordering` --conceptually_related_to--> `Evidence-Based Version Verdict`  [EXTRACTED]
  index.html → README.md
- `Direct Connection from This Device` --references--> `Local Direct URL Requests`  [EXTRACTED]
  index.html → README.md
- `Request Trace` --conceptually_related_to--> `HEAD and Limited GET Inspection`  [EXTRACTED]
  index.html → README.md

## Communities (11 total, 1 thin omitted)

### Community 0 - "Propósito de la aplicación"
Cohesion: 0.11
Nodes (19): Direct Connection from This Device, Evidence Reliability Ordering, Local HTTP Inspector, Request Trace, Authorized Website Review, Desktop Application, Evidence-Based Version Verdict, HEAD and Limited GET Inspection (+11 more)

### Community 1 - "Interfaz de resultados"
Cohesion: 0.19
Nodes (15): addText(), button, emptyState, form, formatMs(), input, makeDetails(), notice (+7 more)

### Community 2 - "Modelos de red"
Cohesion: 0.2
Nodes (6): Detection, Evidence, Flow, Inspection, Target, Transaction

### Community 3 - "Seguridad de solicitudes"
Cohesion: 0.25
Nodes (8): Individual Redirect Review, Private Network Blocking, Per-Redirect Validation, Large-Response Limits, SSRF Risk Reduction, HTTP/HTTPS Web-Port Policy, Intentional Private Network Block, Resource Consumption Risk Reduction

### Community 4 - "Detalle de transacciones"
Cohesion: 0.33
Nodes (7): failed_transaction(), format_headers(), is_textual_content(), millis(), network_error(), request(), transaction_from_response()

### Community 5 - "Cálculo del veredicto"
Cohesion: 0.53
Nodes (5): AppError, detect_version(), inspect_url(), lower_headers(), trusts_direct_php_header_only()

### Community 6 - "Validación de redirecciones"
Cohesion: 0.33
Nodes (6): follow(), is_public_ip(), is_public_v4(), is_public_v6(), is_redirect(), validate_and_resolve()

### Community 8 - "Publicación de versiones"
Cohesion: 0.67
Nodes (3): GitHub Draft Release Workflow, Release Distribution, Package Signing and Hash Verification

## Knowledge Gaps
- **29 isolated node(s):** `form`, `input`, `button`, `notice`, `emptyState` (+24 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **1 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `PHP Version Detector` connect `Propósito de la aplicación` to `Seguridad de solicitudes`?**
  _High betweenness centrality (0.085) - this node is a cross-community bridge._
- **Why does `SSRF Risk Reduction` connect `Seguridad de solicitudes` to `Propósito de la aplicación`?**
  _High betweenness centrality (0.045) - this node is a cross-community bridge._
- **What connects `form`, `input`, `button` to the rest of the system?**
  _29 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Propósito de la aplicación` be split into smaller, more focused modules?**
  _Cohesion score 0.11 - nodes in this community are weakly interconnected._