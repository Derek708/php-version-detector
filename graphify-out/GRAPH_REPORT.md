# Graph Report - .  (2026-10-22)

## Corpus Check
- 9 files · ~8,954 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 73 nodes · 108 edges · 12 communities (9 shown, 3 thin omitted)
- Extraction: 99% EXTRACTED · 1% INFERRED · 0% AMBIGUOUS · INFERRED: 1 edges (avg confidence: 0.8)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- [[_COMMUNITY_Comunidad 0|Comunidad 0]]
- [[_COMMUNITY_Comunidad 1|Comunidad 1]]
- [[_COMMUNITY_Comunidad 2|Comunidad 2]]
- [[_COMMUNITY_Comunidad 3|Comunidad 3]]
- [[_COMMUNITY_Comunidad 4|Comunidad 4]]
- [[_COMMUNITY_Comunidad 5|Comunidad 5]]
- [[_COMMUNITY_Comunidad 6|Comunidad 6]]
- [[_COMMUNITY_Comunidad 7|Comunidad 7]]
- [[_COMMUNITY_Comunidad 10|Comunidad 10]]
- [[_COMMUNITY_Comunidad 11|Comunidad 11]]

## God Nodes (most connected - your core abstractions)
1. `renderResult()` - 6 edges
2. `follow()` - 6 edges
3. `request()` - 6 edges
4. `transaction_from_response()` - 6 edges
5. `addText()` - 5 edges
6. `renderTrace()` - 5 edges
7. `inspect_url()` - 5 edges
8. `validate_and_resolve()` - 5 edges
9. `detect_version()` - 5 edges
10. `millis()` - 5 edges

## Surprising Connections (you probably didn't know these)
- `Local Safe PHP Signal Inspector` --references--> `PHP Version Detector`  [EXTRACTED]
  index.html → README.md
- `Private Network Blocking` --rationale_for--> `SSRF Protection`  [EXTRACTED]
  SECURITY.md → README.md
- `Security Dependency Maintenance` --references--> `Tauri 2`  [EXTRACTED]
  SECURITY.md → README.md
- `Local Safe PHP Signal Inspector` --references--> `Local Direct Requests`  [EXTRACTED]
  index.html → README.md
- `Individual Redirect Validation` --references--> `Per-Redirect Revalidation`  [EXTRACTED]
  index.html → README.md

## Communities (12 total, 3 thin omitted)

### Community 0 - "Comunidad 0"
Cohesion: 0.19
Nodes (15): addText(), button, emptyState, form, formatMs(), input, makeDetails(), notice (+7 more)

### Community 1 - "Comunidad 1"
Cohesion: 0.18
Nodes (9): Detection, Evidence, Flow, Inspection, is_public_ip(), is_public_v4(), is_public_v6(), Target (+1 more)

### Community 2 - "Comunidad 2"
Cohesion: 0.2
Nodes (12): Local Safe PHP Signal Inspector, Authorized Internal Auditing, Desktop Application, Evidence-Based Version Verdict, Local Direct Requests, Not a Vulnerability Scanner, PHP Version Detector, Public URL Inspection (+4 more)

### Community 3 - "Comunidad 3"
Cohesion: 0.33
Nodes (7): failed_transaction(), follow(), is_redirect(), millis(), network_error(), request(), validate_and_resolve()

### Community 4 - "Comunidad 4"
Cohesion: 0.53
Nodes (5): AppError, detect_version(), inspect_url(), lower_headers(), trusts_direct_php_header_only()

### Community 5 - "Comunidad 5"
Cohesion: 0.33
Nodes (6): Individual Redirect Validation, Public IP Validation and Pinning, Per-Redirect Revalidation, Response and Connection Limits, SSRF Protection, Private Network Blocking

### Community 6 - "Comunidad 6"
Cohesion: 0.67
Nodes (3): format_headers(), is_textual_content(), transaction_from_response()

## Knowledge Gaps
- **21 isolated node(s):** `form`, `input`, `button`, `notice`, `emptyState` (+16 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **3 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Public URL Inspection` connect `Comunidad 2` to `Comunidad 5`?**
  _High betweenness centrality (0.029) - this node is a cross-community bridge._
- **Why does `SSRF Protection` connect `Comunidad 5` to `Comunidad 2`?**
  _High betweenness centrality (0.027) - this node is a cross-community bridge._
- **What connects `form`, `input`, `button` to the rest of the system?**
  _21 weakly-connected nodes found - possible documentation gaps or missing edges._