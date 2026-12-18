use studio_core::{
    estimate_session, AudioPreset, EstimateRequest, ServiceKind, StudioStatus, VisualizerEngine,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct StudioWasm;

impl Default for StudioWasm {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen]
impl StudioWasm {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self
    }

    pub fn is_open_ist(&self, ist_minutes: u16) -> bool {
        StudioStatus::is_open_ist(ist_minutes)
    }

    pub fn status_label_ist(&self, ist_minutes: u16) -> String {
        StudioStatus::status_label_ist(ist_minutes).to_string()
    }

    pub fn spectrum_bars(&self, t_sec: f64, preset_id: u8, bars: usize) -> Vec<f64> {
        VisualizerEngine::sample_spectrum(t_sec, AudioPreset::from_u8(preset_id), bars)
    }

    pub fn waveform_points(&self, t_sec: f64, preset_id: u8, points: usize) -> Vec<f64> {
        VisualizerEngine::sample_waveform(t_sec, AudioPreset::from_u8(preset_id), points)
    }

    pub fn estimate_total_inr(
        &self,
        service_id: u8,
        hours: u8,
        include_engineer: bool,
        include_mastering: bool,
    ) -> u32 {
        estimate_session(EstimateRequest {
            service: ServiceKind::from_u8(service_id),
            hours,
            include_engineer,
            include_mastering,
        })
        .total_inr
    }

    pub fn estimate_discount_inr(
        &self,
        service_id: u8,
        hours: u8,
        include_engineer: bool,
        include_mastering: bool,
    ) -> u32 {
        estimate_session(EstimateRequest {
            service: ServiceKind::from_u8(service_id),
            hours,
            include_engineer,
            include_mastering,
        })
        .discount_inr
    }

    pub fn estimate_summary(
        &self,
        service_id: u8,
        hours: u8,
        include_engineer: bool,
        include_mastering: bool,
    ) -> String {
        let svc = ServiceKind::from_u8(service_id);
        let b = estimate_session(EstimateRequest {
            service: svc,
            hours,
            include_engineer,
            include_mastering,
        });
        format!(
            "{} · {} hr(s) · Base ₹{} · Eng ₹{} · Master ₹{} · Discount -₹{}",
            svc.label(),
            b.hours,
            b.base_inr,
            b.engineer_inr,
            b.mastering_inr,
            b.discount_inr
        )
    }
}
