use std::f64::consts::TAU;

pub const OPEN_MINUTE_IST: u16 = 14 * 60; // 2:00 PM IST = 840
pub const MINUTES_PER_DAY: u16 = 24 * 60; // 1440

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AudioPreset {
    VocalWarmth = 0,
    AcousticSession = 1,
    SynthBass = 2,
    MasteringSweep = 3,
}

impl AudioPreset {
    pub fn from_u8(id: u8) -> Self {
        match id {
            1 => Self::AcousticSession,
            2 => Self::SynthBass,
            3 => Self::MasteringSweep,
            _ => Self::VocalWarmth,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ServiceKind {
    StudioRecording = 0,
    MusicProduction = 1,
    VoiceDubbing = 2,
    AcousticSpace = 3,
    PostProduction = 4,
}

impl ServiceKind {
    pub fn from_u8(id: u8) -> Self {
        match id {
            1 => Self::MusicProduction,
            2 => Self::VoiceDubbing,
            3 => Self::AcousticSpace,
            4 => Self::PostProduction,
            _ => Self::StudioRecording,
        }
    }

    pub fn hourly_rate_inr(self) -> u32 {
        match self {
            Self::StudioRecording => 1200,
            Self::MusicProduction => 1800,
            Self::VoiceDubbing => 1000,
            Self::AcousticSpace => 1100,
            Self::PostProduction => 1500,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::StudioRecording => "Studio Recording",
            Self::MusicProduction => "Music Production",
            Self::VoiceDubbing => "Voice & Dubbing",
            Self::AcousticSpace => "Acoustic Space",
            Self::PostProduction => "Post-Production",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EstimateRequest {
    pub service: ServiceKind,
    pub hours: u8,
    pub include_engineer: bool,
    pub include_mastering: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EstimateBreakdown {
    pub hours: u8,
    pub base_inr: u32,
    pub engineer_inr: u32,
    pub mastering_inr: u32,
    pub discount_inr: u32,
    pub total_inr: u32,
}

pub struct StudioStatus;

impl StudioStatus {
    pub fn is_open_ist(ist_minutes_since_midnight: u16) -> bool {
        let mins = ist_minutes_since_midnight % MINUTES_PER_DAY;
        mins >= OPEN_MINUTE_IST
    }

    pub fn status_label_ist(ist_minutes_since_midnight: u16) -> &'static str {
        if Self::is_open_ist(ist_minutes_since_midnight) {
            "OPEN NOW · 2 PM – 12 AM IST"
        } else {
            "OPENS AT 2:00 PM IST"
        }
    }

    pub fn minutes_until_change_ist(ist_minutes_since_midnight: u16) -> u16 {
        let mins = ist_minutes_since_midnight % MINUTES_PER_DAY;
        if mins >= OPEN_MINUTE_IST {
            MINUTES_PER_DAY - mins
        } else {
            OPEN_MINUTE_IST - mins
        }
    }
}

pub struct VisualizerEngine;

impl VisualizerEngine {
    pub fn sample_spectrum(t_sec: f64, preset: AudioPreset, bars: usize) -> Vec<f64> {
        if bars == 0 {
            return Vec::new();
        }
        let t = if t_sec.is_finite() { t_sec } else { 0.0 };
        let (f1, f2, tilt, speed) = match preset {
            AudioPreset::VocalWarmth => (2.1, 4.3, 0.35, 2.2),
            AudioPreset::AcousticSession => (1.6, 3.1, 0.20, 1.7),
            AudioPreset::SynthBass => (3.4, 1.4, 0.65, 3.0),
            AudioPreset::MasteringSweep => (2.6, 5.2, 0.05, 2.6),
        };

        (0..bars)
            .map(|i| {
                let x = (i as f64) / (bars.max(1) as f64);
                let bass_roll = (1.0 - x * tilt).clamp(0.25, 1.0);
                let w1 = (x * TAU * f1 - t * speed).sin() * 0.5 + 0.5;
                let w2 = (x * TAU * f2 + t * (speed * 0.7)).cos() * 0.5 + 0.5;
                let pulse = (t * 2.4 + x * 4.0).sin().abs();
                let raw = (0.48 * w1 + 0.32 * w2 + 0.20 * pulse) * bass_roll;
                raw.clamp(0.08, 1.0)
            })
            .collect()
    }

    pub fn sample_waveform(t_sec: f64, preset: AudioPreset, points: usize) -> Vec<f64> {
        if points == 0 {
            return Vec::new();
        }
        let t = if t_sec.is_finite() { t_sec } else { 0.0 };
        let (freq, mod_freq, amp) = match preset {
            AudioPreset::VocalWarmth => (3.0, 7.0, 0.85),
            AudioPreset::AcousticSession => (2.5, 5.0, 0.78),
            AudioPreset::SynthBass => (2.0, 4.0, 0.96),
            AudioPreset::MasteringSweep => (4.5, 9.0, 0.90),
        };

        (0..points)
            .map(|i| {
                let x = (i as f64) / (points.max(1) as f64);
                let env = (x * std::f64::consts::PI).sin().powf(0.45);
                let primary = (x * TAU * freq - t * 3.8).sin();
                let harmonic = 0.4 * (x * TAU * mod_freq + t * 2.3).cos();
                ((primary + harmonic) * 0.7 * amp * env).clamp(-1.0, 1.0)
            })
            .collect()
    }
}

pub fn estimate_session(req: EstimateRequest) -> EstimateBreakdown {
    let hours = req.hours.clamp(1, 12);
    let h32 = u32::from(hours);
    let base_inr = req.service.hourly_rate_inr() * h32;
    let engineer_inr = if req.include_engineer { 400 * h32 } else { 0 };
    let mastering_inr = if req.include_mastering { 1500 } else { 0 };

    let hourly_subtotal = base_inr + engineer_inr;
    let discount_pct = if hours >= 8 {
        15
    } else if hours >= 4 {
        10
    } else {
        0
    };
    let discount_inr = (hourly_subtotal * discount_pct) / 100;
    let total_inr = hourly_subtotal - discount_inr + mastering_inr;

    EstimateBreakdown {
        hours,
        base_inr,
        engineer_inr,
        mastering_inr,
        discount_inr,
        total_inr,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_closed_before_2pm_ist() {
        assert!(!StudioStatus::is_open_ist(0));
        assert!(!StudioStatus::is_open_ist(839));
        assert_eq!(StudioStatus::status_label_ist(839), "OPENS AT 2:00 PM IST");
    }

    #[test]
    fn status_open_from_2pm_to_midnight_ist() {
        assert!(StudioStatus::is_open_ist(840));
        assert!(StudioStatus::is_open_ist(1200));
        assert!(StudioStatus::is_open_ist(1439));
        assert_eq!(
            StudioStatus::status_label_ist(840),
            "OPEN NOW · 2 PM – 12 AM IST"
        );
    }

    #[test]
    fn status_wraps_minutes_past_midnight() {
        assert!(!StudioStatus::is_open_ist(1440));
        assert!(StudioStatus::is_open_ist(1440 + 840));
    }

    #[test]
    fn minutes_until_change_computes_accurately() {
        assert_eq!(StudioStatus::minutes_until_change_ist(800), 40);
        assert_eq!(StudioStatus::minutes_until_change_ist(1400), 40);
    }

    #[test]
    fn spectrum_respects_bar_count_and_bounds() {
        for id in 0..=3 {
            let bars = VisualizerEngine::sample_spectrum(1.25, AudioPreset::from_u8(id), 32);
            assert_eq!(bars.len(), 32);
            assert!(bars.iter().all(|v| (0.08..=1.0).contains(v)));
        }
    }

    #[test]
    fn spectrum_handles_zero_bars() {
        assert!(VisualizerEngine::sample_spectrum(0.0, AudioPreset::VocalWarmth, 0).is_empty());
    }

    #[test]
    fn spectrum_differs_across_presets_and_time() {
        let a = VisualizerEngine::sample_spectrum(1.0, AudioPreset::VocalWarmth, 16);
        let b = VisualizerEngine::sample_spectrum(1.0, AudioPreset::SynthBass, 16);
        let c = VisualizerEngine::sample_spectrum(2.0, AudioPreset::VocalWarmth, 16);
        assert_ne!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn waveform_respects_points_and_bounds() {
        for id in 0..=3 {
            let pts = VisualizerEngine::sample_waveform(0.75, AudioPreset::from_u8(id), 64);
            assert_eq!(pts.len(), 64);
            assert!(pts.iter().all(|v| (-1.0..=1.0).contains(v)));
        }
    }

    #[test]
    fn waveform_handles_zero_points() {
        assert!(VisualizerEngine::sample_waveform(0.0, AudioPreset::AcousticSession, 0).is_empty());
    }

    #[test]
    fn estimator_base_rates_for_all_services() {
        let expected = [
            (ServiceKind::StudioRecording, 1200),
            (ServiceKind::MusicProduction, 1800),
            (ServiceKind::VoiceDubbing, 1000),
            (ServiceKind::AcousticSpace, 1100),
            (ServiceKind::PostProduction, 1500),
        ];
        for (service, rate) in expected {
            let out = estimate_session(EstimateRequest {
                service,
                hours: 1,
                include_engineer: false,
                include_mastering: false,
            });
            assert_eq!(out.total_inr, rate);
            assert_eq!(out.discount_inr, 0);
        }
    }

    #[test]
    fn estimator_clamps_hours_to_1_to_12() {
        let low = estimate_session(EstimateRequest {
            service: ServiceKind::VoiceDubbing,
            hours: 0,
            include_engineer: false,
            include_mastering: false,
        });
        assert_eq!(low.hours, 1);
        assert_eq!(low.total_inr, 1000);

        let high = estimate_session(EstimateRequest {
            service: ServiceKind::VoiceDubbing,
            hours: 25,
            include_engineer: false,
            include_mastering: false,
        });
        assert_eq!(high.hours, 12);
    }

    #[test]
    fn estimator_applies_engineer_addon() {
        let out = estimate_session(EstimateRequest {
            service: ServiceKind::StudioRecording,
            hours: 2,
            include_engineer: true,
            include_mastering: false,
        });
        assert_eq!(out.base_inr, 2400);
        assert_eq!(out.engineer_inr, 800);
        assert_eq!(out.total_inr, 3200);
    }

    #[test]
    fn estimator_applies_mastering_flat_fee() {
        let out = estimate_session(EstimateRequest {
            service: ServiceKind::StudioRecording,
            hours: 2,
            include_engineer: false,
            include_mastering: true,
        });
        assert_eq!(out.mastering_inr, 1500);
        assert_eq!(out.total_inr, 3900);
    }

    #[test]
    fn estimator_applies_10_percent_discount_at_4_hours() {
        let out = estimate_session(EstimateRequest {
            service: ServiceKind::VoiceDubbing,
            hours: 4,
            include_engineer: false,
            include_mastering: false,
        });
        assert_eq!(out.base_inr, 4000);
        assert_eq!(out.discount_inr, 400);
        assert_eq!(out.total_inr, 3600);
    }

    #[test]
    fn estimator_applies_15_percent_discount_at_8_hours() {
        let out = estimate_session(EstimateRequest {
            service: ServiceKind::VoiceDubbing,
            hours: 8,
            include_engineer: false,
            include_mastering: false,
        });
        assert_eq!(out.base_inr, 8000);
        assert_eq!(out.discount_inr, 1200);
        assert_eq!(out.total_inr, 6800);
    }

    #[test]
    fn estimator_combined_discount_plus_mastering() {
        let out = estimate_session(EstimateRequest {
            service: ServiceKind::StudioRecording,
            hours: 4,
            include_engineer: true,
            include_mastering: true,
        });
        // (1200 + 400) * 4 = 6400; 10% discount = 640; + 1500 mastering = 7260
        assert_eq!(out.discount_inr, 640);
        assert_eq!(out.total_inr, 7260);
    }

    #[test]
    fn service_kind_labels_non_empty() {
        for id in 0..=4 {
            assert!(!ServiceKind::from_u8(id).label().is_empty());
        }
    }

    #[test]
    fn visualizer_handles_nan_time_safely() {
        let bars = VisualizerEngine::sample_spectrum(f64::NAN, AudioPreset::MasteringSweep, 8);
        assert_eq!(bars.len(), 8);
        assert!(bars.iter().all(|v| v.is_finite()));
    }
}
