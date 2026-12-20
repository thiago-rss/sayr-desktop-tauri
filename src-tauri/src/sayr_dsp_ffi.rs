//! Safe Rust FFI bridge to the C++20 `SayrDSPKernel` DSP engine.
//!
//! Enabled via `--features sayr-dsp-kernel` when building alongside the sibling
//! `../sayr-studio-macos/Sources/SayrDSPKernel` directory. When the feature is
//! disabled (e.g. isolated 3-OS CI builds), this module exposes lightweight
//! status metadata without requiring a C++20 toolchain or sibling checkout.

#[cfg(feature = "sayr-dsp-kernel")]
mod sys {
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Debug, Clone, Copy, Default)]
    pub struct SayrDSPTelemetry {
        pub active_voices: i32,
        pub peak_level: f32,
        pub rms_level: f32,
        pub cpu_load_estimate: f32,
        pub ir_length_taps: i32,
        pub is_custom_ir: i32,
        pub gain_reduction_db: f32,
        pub lufs_momentary: f32,
    }

    extern "C" {
        pub fn sayr_dsp_create(sample_rate: f64) -> *mut c_void;
        pub fn sayr_dsp_destroy(kernel: *mut c_void);
        pub fn sayr_dsp_enqueue_pluck(kernel: *mut c_void, frequency_hz: f64, velocity: f64);
        pub fn sayr_dsp_enqueue_mpe_note_on(
            kernel: *mut c_void,
            voice_id: i32,
            frequency_hz: f64,
            velocity: f64,
        );
        pub fn sayr_dsp_enqueue_mpe_note_off(kernel: *mut c_void, voice_id: i32);
        pub fn sayr_dsp_set_voice_pitch_bend(kernel: *mut c_void, voice_id: i32, cents: f64);
        pub fn sayr_dsp_set_voice_expression(
            kernel: *mut c_void,
            voice_id: i32,
            pressure: f64,
            slide: f64,
        );
        pub fn sayr_dsp_set_acoustic_model(
            kernel: *mut c_void,
            timbre_id: i32,
            risha_position: f64,
            room_ambience: f64,
            ir_mix: f64,
        );
        pub fn sayr_dsp_set_spectral_freeze(kernel: *mut c_void, enabled: i32, mix: f64);
        pub fn sayr_dsp_set_percussion_physics(
            kernel: *mut c_void,
            membrane_tension: f64,
            strike_position: f64,
        );
        pub fn sayr_dsp_process_effect(
            kernel: *mut c_void,
            in_left: *const f32,
            in_right: *const f32,
            out_left: *mut f32,
            out_right: *mut f32,
            frame_count: i32,
            dry_wet_mix: f64,
        );
        pub fn sayr_dsp_render(
            kernel: *mut c_void,
            out_left: *mut f32,
            out_right: *mut f32,
            frame_count: i32,
        );
        pub fn sayr_dsp_get_telemetry(kernel: *mut c_void) -> SayrDSPTelemetry;
    }
}

pub fn kernel_ffi_available() -> bool {
    cfg!(feature = "sayr-dsp-kernel")
}

#[cfg(feature = "sayr-dsp-kernel")]
pub struct SayrDspEngine {
    raw: *mut std::ffi::c_void,
}

#[cfg(feature = "sayr-dsp-kernel")]
unsafe impl Send for SayrDspEngine {}

#[cfg(feature = "sayr-dsp-kernel")]
impl SayrDspEngine {
    pub fn new(sample_rate: f64) -> Option<Self> {
        let raw = unsafe { sys::sayr_dsp_create(sample_rate) };
        if raw.is_null() {
            None
        } else {
            Some(Self { raw })
        }
    }

    pub fn set_acoustic_model(
        &mut self,
        timbre_id: i32,
        risha_position: f64,
        room_ambience: f64,
        ir_mix: f64,
    ) {
        unsafe {
            sys::sayr_dsp_set_acoustic_model(
                self.raw,
                timbre_id,
                risha_position,
                room_ambience,
                ir_mix,
            );
        }
    }

    pub fn enqueue_pluck(&mut self, frequency_hz: f64, velocity: f64) {
        unsafe {
            sys::sayr_dsp_enqueue_pluck(self.raw, frequency_hz, velocity);
        }
    }

    pub fn enqueue_mpe_note_on(&mut self, voice_id: i32, frequency_hz: f64, velocity: f64) {
        unsafe {
            sys::sayr_dsp_enqueue_mpe_note_on(self.raw, voice_id, frequency_hz, velocity);
        }
    }

    pub fn enqueue_mpe_note_off(&mut self, voice_id: i32) {
        unsafe {
            sys::sayr_dsp_enqueue_mpe_note_off(self.raw, voice_id);
        }
    }

    pub fn set_voice_pitch_bend(&mut self, voice_id: i32, cents: f64) {
        unsafe {
            sys::sayr_dsp_set_voice_pitch_bend(self.raw, voice_id, cents);
        }
    }

    pub fn set_voice_expression(&mut self, voice_id: i32, pressure: f64, slide: f64) {
        unsafe {
            sys::sayr_dsp_set_voice_expression(self.raw, voice_id, pressure, slide);
        }
    }

    pub fn set_spectral_freeze(&mut self, enabled: bool, mix: f64) {
        unsafe {
            sys::sayr_dsp_set_spectral_freeze(self.raw, if enabled { 1 } else { 0 }, mix);
        }
    }

    pub fn set_percussion_physics(&mut self, membrane_tension: f64, strike_position: f64) {
        unsafe {
            sys::sayr_dsp_set_percussion_physics(self.raw, membrane_tension, strike_position);
        }
    }

    pub fn render(&mut self, out_left: &mut [f32], out_right: &mut [f32]) {
        let frames = out_left.len().min(out_right.len()) as i32;
        if frames <= 0 {
            return;
        }
        unsafe {
            sys::sayr_dsp_render(self.raw, out_left.as_mut_ptr(), out_right.as_mut_ptr(), frames);
        }
    }

    pub fn process_effect(
        &mut self,
        in_left: &[f32],
        in_right: &[f32],
        out_left: &mut [f32],
        out_right: &mut [f32],
        dry_wet_mix: f64,
    ) {
        let frames = in_left
            .len()
            .min(in_right.len())
            .min(out_left.len())
            .min(out_right.len()) as i32;
        if frames <= 0 {
            return;
        }
        unsafe {
            sys::sayr_dsp_process_effect(
                self.raw,
                in_left.as_ptr(),
                in_right.as_ptr(),
                out_left.as_mut_ptr(),
                out_right.as_mut_ptr(),
                frames,
                dry_wet_mix,
            );
        }
    }

    pub fn telemetry(&self) -> sys::SayrDSPTelemetry {
        unsafe { sys::sayr_dsp_get_telemetry(self.raw) }
    }
}

#[cfg(feature = "sayr-dsp-kernel")]
impl Drop for SayrDspEngine {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            unsafe {
                sys::sayr_dsp_destroy(self.raw);
            }
            self.raw = std::ptr::null_mut();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kernel_ffi_feature_flag() {
        assert_eq!(kernel_ffi_available(), cfg!(feature = "sayr-dsp-kernel"));
    }

    #[cfg(feature = "sayr-dsp-kernel")]
    #[test]
    fn test_sayr_dsp_engine_renders_and_processes_effect() {
        let mut engine = SayrDspEngine::new(48000.0).expect("kernel should instantiate");
        engine.set_acoustic_model(0, 0.42, 0.25, 0.58);
        engine.enqueue_mpe_note_on(2, 220.0, 0.85);
        engine.set_voice_pitch_bend(2, 50.0);
        engine.set_voice_expression(2, 0.4, 0.6);

        let mut left = vec![0.0_f32; 512];
        let mut right = vec![0.0_f32; 512];
        engine.render(&mut left, &mut right);

        let peak = left.iter().fold(0.0_f32, |acc, &x| acc.max(x.abs()));
        assert!(peak > 0.001, "Expected non-silent MPE synthesis, got peak={peak}");
        assert!(left.iter().all(|x| x.is_finite()));

        // Verify live audio-through Resonator effect
        let in_l: Vec<f32> = (0..512)
            .map(|i| (2.0 * std::f32::consts::PI * 220.0 * (i as f32) / 48000.0).sin() * 0.4)
            .collect();
        let mut fx_l = vec![0.0_f32; 512];
        let mut fx_r = vec![0.0_f32; 512];
        engine.set_spectral_freeze(true, 0.4);
        engine.process_effect(&in_l, &in_l, &mut fx_l, &mut fx_r, 0.65);
        let fx_peak = fx_l.iter().fold(0.0_f32, |acc, &x| acc.max(x.abs()));
        assert!(fx_peak > 0.01 && fx_peak <= 1.0, "Expected bounded Resonator output, got {fx_peak}");
    }
}
