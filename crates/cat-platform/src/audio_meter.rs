use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{
    IMMDeviceEnumerator, MMDeviceEnumerator, eMultimedia, eRender,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};

pub struct AudioMeter {
    meter: Option<IAudioMeterInformation>,
}

impl Default for AudioMeter {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioMeter {
    pub fn new() -> Self {
        let meter = unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .ok()
                .and_then(|enm| enm.GetDefaultAudioEndpoint(eRender, eMultimedia).ok())
                .and_then(|dev| dev.Activate::<IAudioMeterInformation>(CLSCTX_ALL, None).ok())
        };
        Self { meter }
    }

    pub fn peak(&self) -> f32 {
        let Some(m) = &self.meter else { return 0.0 };
        unsafe { m.GetPeakValue().unwrap_or(0.0) }
    }
}
