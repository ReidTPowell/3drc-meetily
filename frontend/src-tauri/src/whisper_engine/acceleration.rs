use crate::audio::{GpuType, PerformanceTier};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhisperCompiledBackend {
    Metal,
    Cuda,
    Vulkan,
    HipBlas,
    Cpu,
}

impl WhisperCompiledBackend {
    pub fn current() -> Self {
        if cfg!(feature = "cuda") {
            Self::Cuda
        } else if cfg!(feature = "vulkan") {
            Self::Vulkan
        } else if cfg!(feature = "hipblas") {
            Self::HipBlas
        } else if cfg!(target_os = "macos") || cfg!(feature = "metal") {
            Self::Metal
        } else {
            Self::Cpu
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Metal => "Metal",
            Self::Cuda => "Cuda",
            Self::Vulkan => "Vulkan",
            Self::HipBlas => "HipBlas",
            Self::Cpu => "Cpu",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WhisperContextAcceleration {
    pub compiled_backend: WhisperCompiledBackend,
    pub runtime_detected_gpu: GpuType,
    pub use_gpu: bool,
    pub flash_attn: bool,
    pub gpu_device: i32,
}

impl WhisperContextAcceleration {
    pub fn status_label(self) -> &'static str {
        if !self.use_gpu && self.compiled_backend != WhisperCompiledBackend::Cpu {
            return "CPU fallback (GPU unavailable)";
        }
        match (self.compiled_backend, self.flash_attn) {
            (WhisperCompiledBackend::Metal, true) => "Metal GPU with Flash Attention (Ultra-Fast)",
            (WhisperCompiledBackend::Metal, false) => "Metal GPU acceleration",
            (WhisperCompiledBackend::Cuda, true) => "CUDA GPU with Flash Attention (Ultra-Fast)",
            (WhisperCompiledBackend::Cuda, false) => "CUDA GPU acceleration",
            (WhisperCompiledBackend::Vulkan, _) => "Vulkan GPU acceleration",
            (WhisperCompiledBackend::HipBlas, _) => "HIP BLAS GPU acceleration",
            (WhisperCompiledBackend::Cpu, _) => "CPU processing only",
        }
    }

    pub fn cpu_fallback(mut self) -> Self {
        self.use_gpu = false;
        self.flash_attn = false;
        self
    }
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccelerationStatus {
    pub compiled_backend: String,
    pub model_loaded: bool,
    pub using_gpu: bool,
    pub device: Option<String>,
    pub description: String,
    pub fallback_reason: Option<String>,
}

impl Default for AccelerationStatus {
    fn default() -> Self {
        Self { compiled_backend: WhisperCompiledBackend::current().as_str().into(), model_loaded: false,
            using_gpu: false, device: None, description: if WhisperCompiledBackend::current() == WhisperCompiledBackend::Cpu { "CPU-only build; model not loaded." } else { "GPU preferred; acceleration is checked when the model loads." }.into(), fallback_reason: None }
    }
}

/// Try the preferred context once, then retry on CPU when GPU initialization
/// fails. The reported acceleration always describes the context actually used.
pub fn initialize_with_cpu_fallback<T>(preferred: WhisperContextAcceleration, mut create: impl FnMut(WhisperContextAcceleration) -> anyhow::Result<T>) -> anyhow::Result<(T, WhisperContextAcceleration, bool)> {
    match create(preferred) {
        Ok(context) => Ok((context, preferred, false)),
        Err(_) if preferred.use_gpu => {
            let cpu = preferred.cpu_fallback();
            log::warn!("Whisper GPU context initialization failed; retrying on CPU.");
            Ok((create(cpu)?, cpu, true))
        },
        Err(error) => Err(error),
    }
}

/// Probe before entering ggml: older Vulkan backends may abort when no devices
/// exist. Use dynamically loaded Vulkan, so a missing loader is ordinary fallback.
#[cfg(all(windows, feature = "vulkan"))]
pub fn probe_vulkan_device() -> Result<Option<String>, String> {
    use ash::{vk, Entry};
    use std::ffi::CStr;
    let entry = unsafe { Entry::load() }.map_err(|_| "Vulkan runtime is unavailable; using CPU.".to_string())?;
    let app = vk::ApplicationInfo::default().api_version(vk::API_VERSION_1_2);
    let info = vk::InstanceCreateInfo::default().application_info(&app);
    let instance = unsafe { entry.create_instance(&info, None) }.map_err(|_| "Vulkan driver initialization failed; using CPU.".to_string())?;
    let result = (|| {
        let devices = unsafe { instance.enumerate_physical_devices() }.map_err(|_| "No usable Vulkan device could be enumerated.".to_string())?;
        let visible = std::env::var("GGML_VK_VISIBLE_DEVICES").ok();
        let indices = if let Some(visible) = visible {
            let indices: Result<Vec<usize>, _> = visible.split(|c: char| c == ',' || c.is_whitespace()).filter(|s| !s.is_empty()).map(str::parse).collect();
            let indices = indices.map_err(|_| "The Vulkan device selection is invalid; using CPU.".to_string())?;
            if indices.iter().any(|&i| i >= devices.len()) { return Err("The selected Vulkan device is unavailable; using CPU.".into()); }
            indices
        } else {
            let dedicated: Vec<_> = devices.iter().enumerate().filter_map(|(i, &device)| {
                (unsafe { instance.get_physical_device_properties(device) }.device_type == vk::PhysicalDeviceType::DISCRETE_GPU).then_some(i)
            }).collect();
            if dedicated.is_empty() { (0..devices.len()).collect() } else { dedicated }
        };
        let Some(&index) = indices.first() else { return Ok(None) };
        let device = devices[index];
        let properties = unsafe { instance.get_physical_device_properties(device) };
        let queues = unsafe { instance.get_physical_device_queue_family_properties(device) };
        if properties.device_type == vk::PhysicalDeviceType::CPU || properties.api_version < vk::API_VERSION_1_2
            || !queues.iter().any(|queue| queue.queue_count > 0 && queue.queue_flags.contains(vk::QueueFlags::COMPUTE)) { return Ok(None); }
        let name = unsafe { CStr::from_ptr(properties.device_name.as_ptr()) }.to_string_lossy().into_owned();
        Ok(Some(name))
    })();
    unsafe { instance.destroy_instance(None) };
    result
}

pub fn whisper_context_acceleration_for(
    compiled_backend: WhisperCompiledBackend,
    runtime_detected_gpu: GpuType,
    performance_tier: PerformanceTier,
) -> WhisperContextAcceleration {
    let use_gpu = !matches!(compiled_backend, WhisperCompiledBackend::Cpu);
    let fast_tier = matches!(performance_tier, PerformanceTier::High | PerformanceTier::Ultra);
    let flash_attn = match compiled_backend {
        WhisperCompiledBackend::Metal | WhisperCompiledBackend::Cuda => fast_tier,
        WhisperCompiledBackend::Vulkan | WhisperCompiledBackend::HipBlas | WhisperCompiledBackend::Cpu => false,
    };

    WhisperContextAcceleration {
        compiled_backend,
        runtime_detected_gpu,
        use_gpu,
        flash_attn: use_gpu && flash_attn,
        gpu_device: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    #[ignore = "Requires a supplied local model and synthetic PCM fixture; run GPU and no-visible-GPU processes separately"]
    async fn live_gpu_or_cpu_transcription() {
        let models = std::path::PathBuf::from(std::env::var_os("MEETILY_GPU_SMOKE_MODELS").expect("Set the local model directory"));
        let pcm = std::fs::read(std::env::var_os("MEETILY_GPU_SMOKE_PCM").expect("Set a synthetic 16 kHz float PCM fixture")).unwrap();
        assert_eq!(pcm.len() % 4, 0);
        let samples = pcm.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect::<Vec<_>>();
        let engine = super::super::WhisperEngine::new_with_models_dir(Some(models)).unwrap();
        engine.discover_models().await.unwrap();
        let clock = std::time::Instant::now();
        engine.load_model("large-v3-turbo").await.unwrap();
        let status = engine.get_acceleration_status().await;
        let expected_gpu = std::env::var("MEETILY_GPU_EXPECT").as_deref() == Ok("gpu");
        assert_eq!(status.using_gpu, expected_gpu, "Unexpected acceleration: {status:?}");
        let (text, _, _) = engine.transcribe_audio_with_confidence(samples, Some("en".into())).await.unwrap();
        assert!(!text.trim().is_empty(), "Synthetic speech must produce a transcript");
        println!("Verified acceleration: {} device={:?} words={} elapsed_seconds={:.2}", status.description, status.device, text.split_whitespace().count(), clock.elapsed().as_secs_f64());
        engine.unload_model().await;
    }
    #[test]
    fn gpu_initialization_failure_retries_cpu_and_reports_actual_backend() {
        let preferred = whisper_context_acceleration_for(WhisperCompiledBackend::Vulkan, GpuType::Vulkan, PerformanceTier::High);
        let mut attempts = Vec::new();
        let (context, actual, fell_back) = initialize_with_cpu_fallback(preferred, |params| {
            attempts.push(params.use_gpu);
            if params.use_gpu { Err(anyhow::anyhow!("Synthetic GPU initialization failure")) } else { Ok(42) }
        }).unwrap();
        assert_eq!(context, 42); assert_eq!(attempts, [true, false]);
        assert!(fell_back); assert!(!actual.use_gpu); assert!(!actual.flash_attn);
        assert!(actual.status_label().contains("CPU fallback"));
    }
    #[test]
    fn cpu_initialization_error_is_not_retried() {
        let cpu = whisper_context_acceleration_for(WhisperCompiledBackend::Cpu, GpuType::None, PerformanceTier::Low);
        let mut attempts = 0;
        let result = initialize_with_cpu_fallback::<()>(cpu, |_| { attempts += 1; Err(anyhow::anyhow!("Invalid model")) });
        assert!(result.is_err()); assert_eq!(attempts, 1);
    }

    #[test]
    fn acceleration_vulkan_backend_ignores_runtime_cuda_flash_attention() {
        let params = whisper_context_acceleration_for(
            WhisperCompiledBackend::Vulkan,
            GpuType::Cuda,
            PerformanceTier::High,
        );

        assert_eq!(params.compiled_backend, WhisperCompiledBackend::Vulkan);
        assert_eq!(params.runtime_detected_gpu, GpuType::Cuda);
        assert!(params.use_gpu);
        assert!(!params.flash_attn);
    }

    #[test]
    fn acceleration_vulkan_backend_keeps_gpu_without_runtime_gpu_detection() {
        let params = whisper_context_acceleration_for(
            WhisperCompiledBackend::Vulkan,
            GpuType::None,
            PerformanceTier::Low,
        );

        assert!(params.use_gpu);
        assert!(!params.flash_attn);
    }

    #[test]
    fn acceleration_cuda_backend_enables_flash_attention_for_fast_tiers() {
        let high = whisper_context_acceleration_for(
            WhisperCompiledBackend::Cuda,
            GpuType::Cuda,
            PerformanceTier::High,
        );
        let ultra = whisper_context_acceleration_for(
            WhisperCompiledBackend::Cuda,
            GpuType::Cuda,
            PerformanceTier::Ultra,
        );

        assert!(high.use_gpu);
        assert!(high.flash_attn);
        assert!(ultra.use_gpu);
        assert!(ultra.flash_attn);
    }

    #[test]
    fn acceleration_cpu_backend_disables_gpu_and_flash_attention() {
        for runtime_gpu in [GpuType::None, GpuType::Cuda, GpuType::Vulkan] {
            let params = whisper_context_acceleration_for(
                WhisperCompiledBackend::Cpu,
                runtime_gpu,
                PerformanceTier::Ultra,
            );

            assert!(!params.use_gpu);
            assert!(!params.flash_attn);
        }
    }
}
