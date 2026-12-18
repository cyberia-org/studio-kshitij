# COCOMO 2000 Report: Studio KSHITIJ (`cyberia-org/studio-kshitij`)

## 1. Project Overview
- **Project**: Studio KSHITIJ Landing Page (Rust + WebAssembly + HTML5 Canvas)
- **Reference Location**: [Studio KSHITIJ — Google Maps](https://maps.app.goo.gl/mKDYwaJKo2p4cKtD8?g_st=ac) (5th Floor, Flat 5C, Myrtle Croft 2, IQ City MC2, Durgapur, West Bengal 713205)
- **Model**: COCOMO II / 2000 Post-Architecture Model

## 2. Source Lines of Code (KSLOC)
| Module | Language | Estimated SLOC | KSLOC |
|---|---|---:|---:|
| `crates/studio-core` (engine + 18 TDD tests) | Rust | 360 | 0.36 |
| `crates/studio-wasm` (`wasm-bindgen` bridge) | Rust | 95 | 0.095 |
| `web/` (`index.html`, `styles.css`, `app.js`) | HTML / CSS / JS | 510 | 0.51 |
| CI/CD & Docs (`.github/workflows/`, `docs/`) | YAML / Markdown | 175 | 0.175 |
| **Total** | | **1,140** | **1.14** |

## 3. Scale Factors & Exponent ($E$)
Using nominal COCOMO II scale factors ($SF_j$ sum $= 18.97$):
$$E = B + 0.01 \times \sum_{j=1}^{5} SF_j = 0.91 + 0.01 \times 18.97 = 1.0997$$

## 4. Effort & Schedule Estimation
- **Calibration Constants**: $A = 2.94$, $C = 3.67$, $D = 0.28$, $SE = 0.28 + 0.2 \times (E - 0.91) = 0.3179$
- **Effort Adjustment Factor ($EAF$)**: $0.92$ (high tool support, zero external runtime dependencies, pure-Rust TDD)

$$\text{Effort (PM)} = A \times (\text{KSLOC})^{E} \times EAF = 2.94 \times (1.14)^{1.0997} \times 0.92 \approx 3.12 \text{ Person-Months}$$

$$\text{Schedule (TDEV)} = C \times (\text{Effort})^{SE} = 3.67 \times (3.12)^{0.3179} \approx 5.27 \text{ Months}$$

$$\text{Average Staffing} = \frac{3.12}{5.27} \approx 0.59 \text{ FTE}$$

## 5. Summary
- **Estimated Size**: `1.14 KSLOC`
- **Nominal Effort**: `3.12 Person-Months`
- **Nominal Schedule**: `5.27 Months` (delivered in a single automated AI-assisted engineering sprint with 18 passing TDD unit tests and CI/CD to `gh-pages`).
