use windows::core::Interface;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;

use super::Result;

pub struct Bgra2Nv12 {
    video_device: ID3D11VideoDevice,
    video_context: ID3D11VideoContext,
    processor: ID3D11VideoProcessor,
    enumerator: ID3D11VideoProcessorEnumerator,
    device: ID3D11Device,
    width: u32,
    height: u32,
    nv12: ID3D11Texture2D,
    output_view: ID3D11VideoProcessorOutputView,
    staging: Option<ID3D11Texture2D>,
}

impl Bgra2Nv12 {
    pub fn new(
        device: &ID3D11Device,
        src_width: u32,
        src_height: u32,
        width: u32,
        height: u32,
        fps: u32,
    ) -> Result<Self> {
        unsafe {
            let video_device: ID3D11VideoDevice = device.cast()?;
            let context = device.GetImmediateContext()?;
            let video_context: ID3D11VideoContext = context.cast()?;

            let content_desc = D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
                InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
                InputFrameRate: DXGI_RATIONAL {
                    Numerator: fps.max(1),
                    Denominator: 1,
                },
                InputWidth: src_width,
                InputHeight: src_height,
                OutputFrameRate: DXGI_RATIONAL {
                    Numerator: fps.max(1),
                    Denominator: 1,
                },
                OutputWidth: width,
                OutputHeight: height,
                Usage: D3D11_VIDEO_USAGE_PLAYBACK_NORMAL,
            };

            let enumerator = video_device.CreateVideoProcessorEnumerator(&content_desc)?;
            let processor = video_device.CreateVideoProcessor(&enumerator, 0)?;

            let source = RECT {
                left: 0,
                top: 0,
                right: src_width as i32,
                bottom: src_height as i32,
            };
            let dest = RECT {
                left: 0,
                top: 0,
                right: width as i32,
                bottom: height as i32,
            };
            video_context.VideoProcessorSetStreamSourceRect(&processor, 0, true, Some(&source));
            video_context.VideoProcessorSetStreamDestRect(&processor, 0, true, Some(&dest));

            let nv12_desc = D3D11_TEXTURE2D_DESC {
                Width: width,
                Height: height,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_NV12,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_VIDEO_ENCODER.0) as u32,
                CPUAccessFlags: 0,
                MiscFlags: 0,
            };
            let mut nv12: Option<ID3D11Texture2D> = None;
            device.CreateTexture2D(&nv12_desc, None, Some(&mut nv12))?;
            let nv12 = nv12.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;

            let ovd = D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC {
                ViewDimension: D3D11_VPOV_DIMENSION_TEXTURE2D,
                Anonymous: D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC_0 {
                    Texture2D: D3D11_TEX2D_VPOV { MipSlice: 0 },
                },
            };
            let mut output_view: Option<ID3D11VideoProcessorOutputView> = None;
            video_device.CreateVideoProcessorOutputView(
                &nv12,
                &enumerator,
                &ovd,
                Some(&mut output_view),
            )?;
            let output_view = output_view
                .ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;

            Ok(Self {
                video_device,
                video_context,
                processor,
                enumerator,
                device: device.clone(),
                width,
                height,
                nv12,
                output_view,
                staging: None,
            })
        }
    }

    pub fn convert_to_cpu(&mut self, bgra: &ID3D11Texture2D) -> Result<Vec<u8>> {
        self.blit(bgra, &self.output_view.clone())?;
        unsafe {
            let context = self.device.GetImmediateContext()?;
            if self.staging.is_none() {
                let desc = D3D11_TEXTURE2D_DESC {
                    Width: self.width,
                    Height: self.height,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: DXGI_FORMAT_NV12,
                    SampleDesc: DXGI_SAMPLE_DESC {
                        Count: 1,
                        Quality: 0,
                    },
                    Usage: D3D11_USAGE_STAGING,
                    BindFlags: 0,
                    CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                    MiscFlags: 0,
                };
                let mut staging = None;
                self.device.CreateTexture2D(&desc, None, Some(&mut staging))?;
                self.staging = staging;
            }
            let staging = self.staging.as_ref().unwrap();
            context.CopyResource(staging, &self.nv12);

            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            context.Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;

            let w = self.width as usize;
            let h = self.height as usize;
            let pitch = mapped.RowPitch as usize;
            let src = mapped.pData as *const u8;

            let mut out = Vec::with_capacity(w * h + w * h / 2);
            for row in 0..h {
                let line = std::slice::from_raw_parts(src.add(row * pitch), w);
                out.extend_from_slice(line);
            }
            let uv_base = src.add(h * pitch);
            for row in 0..(h / 2) {
                let line = std::slice::from_raw_parts(uv_base.add(row * pitch), w);
                out.extend_from_slice(line);
            }
            context.Unmap(staging, 0);
            Ok(out)
        }
    }

    fn blit(
        &mut self,
        bgra: &ID3D11Texture2D,
        output_view: &ID3D11VideoProcessorOutputView,
    ) -> Result<()> {
        unsafe {
            let ivd = D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC {
                FourCC: 0,
                ViewDimension: D3D11_VPIV_DIMENSION_TEXTURE2D,
                Anonymous: D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC_0 {
                    Texture2D: D3D11_TEX2D_VPIV {
                        MipSlice: 0,
                        ArraySlice: 0,
                    },
                },
            };
            let mut input_view: Option<ID3D11VideoProcessorInputView> = None;
            self.video_device.CreateVideoProcessorInputView(
                bgra,
                &self.enumerator,
                &ivd,
                Some(&mut input_view),
            )?;
            let input_view = input_view
                .ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;

            let stream = D3D11_VIDEO_PROCESSOR_STREAM {
                Enable: true.into(),
                OutputIndex: 0,
                InputFrameOrField: 0,
                PastFrames: 0,
                FutureFrames: 0,
                ppPastSurfaces: std::ptr::null_mut(),
                pInputSurface: std::mem::ManuallyDrop::new(Some(input_view)),
                ppFutureSurfaces: std::ptr::null_mut(),
                ppPastSurfacesRight: std::ptr::null_mut(),
                pInputSurfaceRight: std::mem::ManuallyDrop::new(None),
                ppFutureSurfacesRight: std::ptr::null_mut(),
            };

            let mut streams = [stream];
            self.video_context
                .VideoProcessorBlt(&self.processor, output_view, 0, &streams)?;
            let _ = std::mem::ManuallyDrop::take(&mut streams[0].pInputSurface);
            let _ = std::mem::ManuallyDrop::take(&mut streams[0].pInputSurfaceRight);
            Ok(())
        }
    }
}
