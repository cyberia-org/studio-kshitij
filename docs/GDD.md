# Design Document (GDD): Studio KSHITIJ Landing Page

## 1. Purpose
Provide a fast, mobile-friendly web presence for **Studio KSHITIJ** (Durgapur, West Bengal) powered by Rust + WebAssembly.

## 2. Core Components
- **IST Live Status (`StudioStatus`)**: Evaluates `14:00–24:00 IST` (`840..1440` minutes) to show `OPEN NOW · 2 PM – 12 AM IST` or `OPENS AT 2:00 PM IST`.
- **WASM Acoustic Console (`VisualizerEngine`)**: Deterministic harmonic spectrum + waveform synthesis across 4 presets (`VocalWarmth`, `AcousticSession`, `SynthBass`, `MasteringSweep`) rendered on HiDPI `<canvas>`.
- **Session Estimator (`estimate_session`)**: Computes INR pricing across 5 studio services with optional Sound Engineer (`+₹400/hr`), Release Mastering (`+₹1,500`), and multi-hour discounts (`10%` for `>=4h`, `15%` for `>=8h`).
