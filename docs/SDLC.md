# Software Development Life Cycle (SDLC): Studio KSHITIJ

1. **Discovery**: Resolve location, hours, phone, and service metadata from the Google Maps reference link.
2. **TDD Core**: Implement `studio-core` with 18 unit tests covering IST boundaries, visualizer invariants, and estimator math.
3. **WASM Bridge**: Expose `StudioWasm` in `crates/studio-wasm`.
4. **Responsive UI**: Build mobile-first landing page in `web/`.
5. **CI/CD & Verification**: Automated `ci.yml` + `pages.yml` (`gh-pages` branch) and headless Chromium desktop/mobile validation.
