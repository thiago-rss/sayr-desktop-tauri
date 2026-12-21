//! Safe Rust FFI bridge to the C++20 `SayrDSPKernel` DSP engine (Phases 1–9).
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
        // Phase 7B: FX Rack v2 + Modulation
        pub fn sayr_dsp_set_fx_rack_v2(
            kernel: *mut c_void,
            svf_mode: i32,
            svf_cutoff_hz: f64,
            svf_resonance: f64,
            phaser_mix: f64,
            tremolo_depth: f64,
            tremolo_rate_hz: f64,
            spring_mix: f64,
        );
        pub fn sayr_dsp_set_modulation(
            kernel: *mut c_void,
            lfo_rate_hz: f64,
            lfo_to_filter: f64,
            env_to_filter: f64,
            tremolo_stereo_spread: f64,
            duck_shimmer: f64,
        );
        // Phase 8B: Harmonizer 24-TET, Granular, Tape Echo, Mid-Side, Mod Matrix & 2D Stage
        pub fn sayr_dsp_set_harmonizer(
            kernel: *mut c_void,
            mix: f64,
            voice1_cents: f64,
            voice2_cents: f64,
        );
        pub fn sayr_dsp_set_granular(
            kernel: *mut c_void,
            mix: f64,
            grain_ms: f64,
            pitch_cents: f64,
            spray: f64,
        );
        pub fn sayr_dsp_set_tape_echo(
            kernel: *mut c_void,
            mix: f64,
            time_ms: f64,
            feedback: f64,
            wow_flutter: f64,
        );
        pub fn sayr_dsp_set_mid_side(kernel: *mut c_void, width: f64, bass_mono_hz: f64);
        pub fn sayr_dsp_set_mod_slot(
            kernel: *mut c_void,
            slot_index: i32,
            source_id: i32,
            dest_id: i32,
            amount: f64,
        );
        pub fn sayr_dsp_set_stage_2d(kernel: *mut c_void, azimuth: f64, distance: f64);
        // Phase 9C: Micro-Realism & Mic/Preamp Modeling
        pub fn sayr_dsp_set_micro_realism(
            kernel: *mut c_void,
            amount: f64,
            fret_noise: f64,
            key_release: f64,
            breath_noise: f64,
        );
        pub fn sayr_dsp_set_mic_preamp(
            kernel: *mut c_void,
            profile_id: i32,
            drive: f64,
            color: f64,
        );
        // Phase 9A: True Multi-Bus Render
        pub fn sayr_dsp_render_multibus(
            kernel: *mut c_void,
            inst_l: *mut f32,
            inst_r: *mut f32,
            perc_l: *mut f32,
            perc_r: *mut f32,
            frame_count: i32,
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

pub const SAYR_DSP_FFI_ABI_VERSION: &str = "9.0.0";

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

    pub fn set_fx_rack_v2(
        &mut self,
        svf_mode: i32,
        svf_cutoff_hz: f64,
        svf_resonance: f64,
        phaser_mix: f64,
        tremolo_depth: f64,
        tremolo_rate_hz: f64,
        spring_mix: f64,
    ) {
        unsafe {
            sys::sayr_dsp_set_fx_rack_v2(
                self.raw,
                svf_mode,
                svf_cutoff_hz,
                svf_resonance,
                phaser_mix,
                tremolo_depth,
                tremolo_rate_hz,
                spring_mix,
            );
        }
    }

    pub fn set_modulation(
        &mut self,
        lfo_rate_hz: f64,
        lfo_to_filter: f64,
        env_to_filter: f64,
        tremolo_stereo_spread: f64,
        duck_shimmer: f64,
    ) {
        unsafe {
            sys::sayr_dsp_set_modulation(
                self.raw,
                lfo_rate_hz,
                lfo_to_filter,
                env_to_filter,
                tremolo_stereo_spread,
                duck_shimmer,
            );
        }
    }

    pub fn set_harmonizer(&mut self, mix: f64, voice1_cents: f64, voice2_cents: f64) {
        unsafe {
            sys::sayr_dsp_set_harmonizer(self.raw, mix, voice1_cents, voice2_cents);
        }
    }

    pub fn set_granular(&mut self, mix: f64, grain_ms: f64, pitch_cents: f64, spray: f64) {
        unsafe {
            sys::sayr_dsp_set_granular(self.raw, mix, grain_ms, pitch_cents, spray);
        }
    }

    pub fn set_tape_echo(&mut self, mix: f64, time_ms: f64, feedback: f64, wow_flutter: f64) {
        unsafe {
            sys::sayr_dsp_set_tape_echo(self.raw, mix, time_ms, feedback, wow_flutter);
        }
    }

    pub fn set_mid_side(&mut self, width: f64, bass_mono_hz: f64) {
        unsafe {
            sys::sayr_dsp_set_mid_side(self.raw, width, bass_mono_hz);
        }
    }

    pub fn set_mod_slot(&mut self, slot_index: i32, source_id: i32, dest_id: i32, amount: f64) {
        unsafe {
            sys::sayr_dsp_set_mod_slot(self.raw, slot_index, source_id, dest_id, amount);
        }
    }

    pub fn set_stage_2d(&mut self, azimuth: f64, distance: f64) {
        unsafe {
            sys::sayr_dsp_set_stage_2d(self.raw, azimuth, distance);
        }
    }

    pub fn set_micro_realism(
        &mut self,
        amount: f64,
        fret_noise: f64,
        key_release: f64,
        breath_noise: f64,
    ) {
        unsafe {
            sys::sayr_dsp_set_micro_realism(
                self.raw,
                amount,
                fret_noise,
                key_release,
                breath_noise,
            );
        }
    }

    pub fn set_mic_preamp(&mut self, profile_id: i32, drive: f64, color: f64) {
        unsafe {
            sys::sayr_dsp_set_mic_preamp(self.raw, profile_id, drive, color);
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

    pub fn render_multibus(
        &mut self,
        inst_l: &mut [f32],
        inst_r: &mut [f32],
        perc_l: &mut [f32],
        perc_r: &mut [f32],
    ) {
        let frames = inst_l
            .len()
            .min(inst_r.len())
            .min(perc_l.len())
            .min(perc_r.len()) as i32;
        if frames <= 0 {
            return;
        }
        unsafe {
            sys::sayr_dsp_render_multibus(
                self.raw,
                inst_l.as_mut_ptr(),
                inst_r.as_mut_ptr(),
                perc_l.as_mut_ptr(),
                perc_r.as_mut_ptr(),
                frames,
            );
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
    fn test_kernel_ffi_feature_flag_and_abi_version() {
        assert_eq!(kernel_ffi_available(), cfg!(feature = "sayr-dsp-kernel"));
        assert_eq!(SAYR_DSP_FFI_ABI_VERSION, "9.0.0");
    }

    #[cfg(feature = "sayr-dsp-kernel")]
    #[test]
    fn test_sayr_dsp_engine_renders_and_processes_effect() {
        let mut engine = SayrDspEngine::new(48000.0).expect("kernel should instantiate");
        engine.set_acoustic_model(0, 0.42, 0.25, 0.58);
        engine.set_fx_rack_v2(1, 5400.0, 1.2, 0.2, 0.15, 4.0, 0.12);
        engine.set_modulation(0.7, 0.1, 0.15, 0.6, 0.2);
        engine.set_harmonizer(0.25, 350.0, 700.0);
        engine.set_granular(0.15, 140.0, 700.0, 0.2);
        engine.set_tape_echo(0.2, 340.0, 0.35, 0.25);
        engine.set_mid_side(1.15, 120.0);
        engine.set_mod_slot(0, 1, 1, 0.25);
        engine.set_stage_2d(0.1, 0.3);
        engine.set_micro_realism(0.35, 0.5, 0.4, 0.45);
        engine.set_mic_preamp(4, 0.25, 0.6);
        engine.enqueue_mpe_note_on(2, 220.0, 0.85);
        engine.set_voice_pitch_bend(2, 50.0);
        engine.set_voice_expression(2, 0.4, 0.6);

        let mut left = vec![0.0_f32; 512];
        let mut right = vec![0.0_f32; 512];
        engine.render(&mut left, &mut right);

        let peak = left.iter().fold(0.0_f32, |acc, &x| acc.max(x.abs()));
        assert!(peak > 0.001, "Expected non-silent MPE synthesis, got peak={peak}");
        assert!(left.iter().all(|x| x.is_finite()));

        // Verify Multi-Bus split output (Phase 9A)
        let mut inst_l = vec![0.0_f32; 256];
        let mut inst_r = vec![0.0_f32; 256];
        let mut perc_l = vec![0.0_f32; 256];
        let mut perc_r = vec![0.0_f32; 256];
        engine.render_multibus(&mut inst_l, &mut inst_r, &mut perc_l, &mut perc_r);
        assert!(inst_l.iter().all(|x| x.is_finite()));
        assert!(perc_l.iter().all(|x| x.is_finite()));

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
