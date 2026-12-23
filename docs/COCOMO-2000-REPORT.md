# COCOMO II.2000 & COCOMO 81 Engineering Report — `COCOMO 2000 Report: Studio KSHITIJ (`cyberia-org/studio-kshitij`)`

- **Repository:** https://github.com/cyberia-org/studio-kshitij
- **Web Report (GitHub Pages):** https://cyberia-org.github.io/studio-kshitij/cocomo.html
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `pkg/`, `Cargo.lock`, `COCOMO-2000-REPORT.md`, `web/cocomo.html`, binary assets

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Web Frontend (`web/`) | 3 | 957 | 105 | 8 | **844** |
| Rust (`crates/*`) | 4 | 499 | 55 | 1 | **443** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 4 | 45 | 8 | 0 | **37** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **1,347** |
| **All Tracked Text Total** | **16** | — | — | — | **1,405** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 1.347$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 1.347 | 3.28 | 498.8 | 3.93 | 0.84 | **$36,938** | **31,39,761** |
| Basic COCOMO 81 — Semi-Detached | 1.347 | 4.19 | 636.6 | 4.13 | 1.01 | **$47,146** | **40,07,396** |
| COCOMO II.2000 — Nominal | 1.347 | 4.08 | 620.1 | 5.74 | 0.71 | **$45,924** | **39,03,572** |
| COCOMO II.2000 — Classical Calibrated | 1.347 | 1.85 | 281.5 | 4.42 | 0.42 | **$20,848** | **17,72,078** |
| COCOMO II.2000 — AI-Tools Calibrated | 1.347 | 0.80 | 122.3 | 3.45 | 0.23 | **$9,061** | **7,70,153** |

### B. All Tracked Text ($K = 1.405$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 1.405 | 3.43 | 521.3 | 3.99 | 0.86 | **$38,610** | **32,81,865** |
| Basic COCOMO 81 — Semi-Detached | 1.405 | 4.39 | 667.4 | 4.20 | 1.05 | **$49,425** | **42,01,149** |
| COCOMO II.2000 — Nominal | 1.405 | 4.27 | 649.5 | 5.82 | 0.73 | **$48,104** | **40,88,804** |
| COCOMO II.2000 — Classical Calibrated | 1.405 | 1.93 | 293.9 | 4.48 | 0.43 | **$21,769** | **18,50,378** |
| COCOMO II.2000 — AI-Tools Calibrated | 1.405 | 0.84 | 127.4 | 3.49 | 0.24 | **$9,436** | **8,02,035** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **1,347 SLOC** (`10` files) | **1,405 SLOC** (`16` files) |
| **COCOMO II.2000 — Nominal** | **4.08 PM** · 5.74 mo · **$45,924** (`39,03,572 INR`) | 4.27 PM · 5.82 mo · **$48,104** (`40,88,804 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **1.85 PM** · 4.42 mo · **$20,848** (`17,72,078 INR`) | 1.93 PM · 4.48 mo · **$21,769** (`18,50,378 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.80 PM** · 3.45 mo · **$9,061** (`7,70,153 INR`) | 0.84 PM · 3.49 mo · **$9,436** (`8,02,035 INR`) |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **6** attributed AI session(s) and enriched via `gh` for `cyberia-org/studio-kshitij`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`cyberia-org/studio-kshitij`](https://github.com/cyberia-org/studio-kshitij) (Public, `214 KB` on GitHub) |
| **Primary Language (`gh`)** | `HTML` |
| **Attributed AI Sessions** | **6** |
| **Deduplicated Brain Data** | **0.43 MB** (`438.6 KB`) |
| **Raw Brain On-Disk Footprint** | 1.11 MB (`1,133.9 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **24,480** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.33 KB/SLOC` (`18.2 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `2.05x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$9,061** (`7,70,153 INR`, `0.80 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.50% share)** | **$2** (`151 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 229.9 KB | 0.22 MB | 52.4% |
| Steps, Tasks & Messages | 64.8 KB | 0.06 MB | 14.8% |
| Scratch Scripts (`scratch/`) | 44.1 KB | 0.04 MB | 10.1% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 99.7 KB | 0.10 MB | 22.7% |

<!-- END_BRAIN_DATA_ADDENDUM -->
