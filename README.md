# Studio KSHITIJ — Durgapur Landing Page

Mobile-first landing page for **Studio KSHITIJ** (Durgapur, West Bengal) built with **Rust + WebAssembly (`wasm-bindgen` / `wasm-pack`)** and HTML5 Canvas, featuring a live WASM acoustic spectrum & waveform console, IST studio open/closed status indicator, and interactive INR session estimator.

- **Live Site**: https://cyberia-org.github.io/studio-kshitij/
- **Google Maps**: https://maps.app.goo.gl/mKDYwaJKo2p4cKtD8?g_st=ac
- **Address**: 5th Floor, Flat No. 5C, Myrtle Croft 2 (IQ City MC2 Building), Mohunbagan Avenue, Bijra / B-Zone, Durgapur, West Bengal 713205
- **Hours**: Open Daily (Mon–Sun), 2:00 PM – 12:00 AM IST
- **Phone**: +91 93320 08432

## Documentation
- [GDD](docs/GDD.md)
- [SDLC](docs/SDLC.md)
- [Agile Sprints](docs/AGILE-SPRINTS.md)
- [COCOMO 2000 Report](docs/COCOMO-2000-REPORT.md)

## Local Verification
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
wasm-pack build crates/studio-wasm --release --target web --out-dir ../../web/pkg
```
