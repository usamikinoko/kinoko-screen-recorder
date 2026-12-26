use windows::Win32::Graphics::Direct3D::D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;

use super::Result;

fn stage(_name: &str, error: windows::core::Error) -> windows::core::Error {
    error
}

const VS_BYTECODE: &[u8] = include_bytes!("shader_vs.cso");
const PS_Y_BYTECODE: &[u8] = include_bytes!("shader_y.cso");
const PS_UV_BYTECODE: &[u8] = include_bytes!("shader_uv.cso");

#[repr(C)]
#[derive(Clone, Copy)]
struct ShaderParams {
    source_rect: [f32; 4],
    source_size: [f32; 4],
    output_size: [f32; 4],
    saturation: f32,
    padding: [f32; 3],
}

#[derive(Clone, Copy, Debug)]
pub struct SourceArea {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl SourceArea {
    pub fn full(width: u32, height: u32) -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            width: width as f32,
            height: height as f32,
        }
    }
}

pub struct Bgra2Nv12 {
    context: ID3D11DeviceContext,
    _vs: ID3D11VertexShader,
    ps_y: ID3D11PixelShader,
    ps_uv: ID3D11PixelShader,
    sampler: ID3D11SamplerState,
    rasterizer: ID3D11RasterizerState,
    params: ID3D11Buffer,
    y_texture: ID3D11Texture2D,
    uv_texture: ID3D11Texture2D,
    y_rtv: ID3D11RenderTargetView,
    uv_rtv: ID3D11RenderTargetView,
    y_staging: ID3D11Texture2D,
    uv_staging: ID3D11Texture2D,
    width: u32,
    height: u32,
}

impl Bgra2Nv12 {
    pub fn new(device: &ID3D11Device, width: u32, height: u32) -> Result<Self> {
        unsafe {
            let context = device.GetImmediateContext()?;
            let vs = create_shader(device, VS_BYTECODE)?;
            let ps_y = create_pixel_shader(device, PS_Y_BYTECODE)?;
            let ps_uv = create_pixel_shader(device, PS_UV_BYTECODE)?;

            let sampler_desc = D3D11_SAMPLER_DESC {
                Filter: D3D11_FILTER_MIN_MAG_LINEAR_MIP_POINT,
                AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
                AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
                AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                ComparisonFunc: D3D11_COMPARISON_NEVER,
                MaxLOD: f32::MAX,
                MaxAnisotropy: 1,
                ..Default::default()
            };
            let mut sampler: Option<ID3D11SamplerState> = None;
            device.CreateSamplerState(&sampler_desc, Some(&mut sampler))?;
            let sampler = sampler.unwrap();

            let rasterizer_desc = D3D11_RASTERIZER_DESC {
                FillMode: D3D11_FILL_SOLID,
                CullMode: D3D11_CULL_NONE,
                DepthClipEnable: true.into(),
                ..Default::default()
            };
            let mut rasterizer: Option<ID3D11RasterizerState> = None;
            device.CreateRasterizerState(&rasterizer_desc, Some(&mut rasterizer))?;
            let rasterizer = rasterizer.unwrap();

            let buffer_desc = D3D11_BUFFER_DESC {
                ByteWidth: std::mem::size_of::<ShaderParams>() as u32,
                Usage: D3D11_USAGE_DYNAMIC,
                BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
                MiscFlags: 0,
                StructureByteStride: 0,
            };
            let mut params: Option<ID3D11Buffer> = None;
            device.CreateBuffer(&buffer_desc, None, Some(&mut params))?;
            let params = params.unwrap();

            let y_texture = create_texture(
                device,
                width,
                height,
                DXGI_FORMAT_R8_UNORM,
                D3D11_BIND_RENDER_TARGET.0 as u32,
                D3D11_USAGE_DEFAULT,
                0,
            )?;
            let uv_texture = create_texture(
                device,
                width / 2,
                height / 2,
                DXGI_FORMAT_R8G8_UNORM,
                D3D11_BIND_RENDER_TARGET.0 as u32,
                D3D11_USAGE_DEFAULT,
                0,
            )?;
            let y_staging = create_texture(
                device,
                width,
                height,
                DXGI_FORMAT_R8_UNORM,
                0,
                D3D11_USAGE_STAGING,
                D3D11_CPU_ACCESS_READ.0 as u32,
            )?;
            let uv_staging = create_texture(
                device,
                width / 2,
                height / 2,
                DXGI_FORMAT_R8G8_UNORM,
                0,
                D3D11_USAGE_STAGING,
                D3D11_CPU_ACCESS_READ.0 as u32,
            )?;

            let mut y_rtv: Option<ID3D11RenderTargetView> = None;
            device.CreateRenderTargetView(&y_texture, None, Some(&mut y_rtv))?;
            let mut uv_rtv: Option<ID3D11RenderTargetView> = None;
            device.CreateRenderTargetView(&uv_texture, None, Some(&mut uv_rtv))?;

            Ok(Self {
                context,
                _vs: vs,
                ps_y,
                ps_uv,
                sampler,
                rasterizer,
                params,
                y_texture,
                uv_texture,
                y_rtv: y_rtv.unwrap(),
                uv_rtv: uv_rtv.unwrap(),
                y_staging,
                uv_staging,
                width,
                height,
            })
        }
    }

    pub fn convert(
        &mut self,
        source: &ID3D11Texture2D,
        area: SourceArea,
        saturation: f32,
        destination: *mut u8,
    ) -> Result<()> {
        if self.width < 2 || self.height < 2 || self.width % 2 != 0 || self.height % 2 != 0 {
            return Err(super::RecorderError::TypeNegotiation(
                "output size must be even".into(),
            ));
        }
        unsafe {
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            source.GetDesc(&mut desc);
            let tex_w = desc.Width as f32;
            let tex_h = desc.Height as f32;
            let x = area.x.clamp(0.0, tex_w - 1.0);
            let y = area.y.clamp(0.0, tex_h - 1.0);
            let width = area.width.min(tex_w - x).max(1.0);
            let height = area.height.min(tex_h - y).max(1.0);

            let mut srv: Option<ID3D11ShaderResourceView> = None;
            let device = source.GetDevice().map_err(|e| stage("device", e))?;
            device
                .CreateShaderResourceView(source, None, Some(&mut srv))
                .map_err(|e| stage("srv", e))?;
            let srv = srv.unwrap();
            let rect = [x, y, width, height];

            self.context.RSSetState(Some(&self.rasterizer));
            self.context
                .IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            self.context.VSSetShader(&self._vs, None);
            self.context.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
            self.context
                .PSSetConstantBuffers(0, Some(&[Some(self.params.clone())]));
            let views = [Some(srv)];
            self.context.PSSetShaderResources(0, Some(&views));

            self.draw_pass(
                &self.ps_y.clone(),
                &self.y_rtv.clone(),
                self.width,
                self.height,
                rect,
                tex_w,
                tex_h,
                saturation,
            )?;
            self.draw_pass(
                &self.ps_uv.clone(),
                &self.uv_rtv.clone(),
                self.width / 2,
                self.height / 2,
                rect,
                tex_w,
                tex_h,
                saturation,
            )?;

            let null_views: [Option<ID3D11ShaderResourceView>; 1] = [None];
            self.context.PSSetShaderResources(0, Some(&null_views));

            self.context.CopyResource(&self.y_staging, &self.y_texture);
            self.context.CopyResource(&self.uv_staging, &self.uv_texture);
            self.context.Flush();

            let w = self.width as usize;
            let h = self.height as usize;
            self.read_plane(&self.y_staging, destination, 0, w, self.height)?;
            self.read_plane(
                &self.uv_staging,
                destination,
                w * h,
                w,
                self.height / 2,
            )?;
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_pass(
        &mut self,
        shader: &ID3D11PixelShader,
        rtv: &ID3D11RenderTargetView,
        width: u32,
        height: u32,
        rect: [f32; 4],
        tex_w: f32,
        tex_h: f32,
        saturation: f32,
    ) -> Result<()> {
        let params = ShaderParams {
            source_rect: rect,
            source_size: [tex_w, tex_h, 0.0, 0.0],
            output_size: [width as f32, height as f32, 0.0, 0.0],
            saturation,
            padding: [0.0; 3],
        };
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        self.context
            .Map(
                &self.params,
                0,
                D3D11_MAP_WRITE_DISCARD,
                0,
                Some(&mut mapped),
            )
            .map_err(|e| stage("map_params", e))?;
        *(mapped.pData as *mut ShaderParams) = params;
        self.context.Unmap(&self.params, 0);

        let viewport = D3D11_VIEWPORT {
            TopLeftX: 0.0,
            TopLeftY: 0.0,
            Width: width as f32,
            Height: height as f32,
            MinDepth: 0.0,
            MaxDepth: 1.0,
        };
        self.context
            .OMSetRenderTargets(Some(&[Some(rtv.clone())]), None);
        self.context.RSSetViewports(Some(&[viewport]));
        self.context.PSSetShader(shader, None);
        self.context.Draw(3, 0);
        Ok(())
    }

    unsafe fn read_plane(
        &self,
        staging: &ID3D11Texture2D,
        destination: *mut u8,
        offset: usize,
        row_bytes: usize,
        rows: u32,
    ) -> Result<()> {
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        self.context
            .Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
            .map_err(|e| stage("map_staging", e))?;
        let pitch = mapped.RowPitch as usize;
        let src = mapped.pData as *const u8;
        for row in 0..rows as usize {
            std::ptr::copy_nonoverlapping(
                src.add(row * pitch),
                destination.add(offset + row * row_bytes),
                row_bytes,
            );
        }
        self.context.Unmap(staging, 0);
        Ok(())
    }
}

unsafe fn create_shader(device: &ID3D11Device, bytes: &[u8]) -> Result<ID3D11VertexShader> {
    let mut shader: Option<ID3D11VertexShader> = None;
    device.CreateVertexShader(bytes, None, Some(&mut shader))?;
    Ok(shader.unwrap())
}

unsafe fn create_pixel_shader(device: &ID3D11Device, bytes: &[u8]) -> Result<ID3D11PixelShader> {
    let mut shader: Option<ID3D11PixelShader> = None;
    device.CreatePixelShader(bytes, None, Some(&mut shader))?;
    Ok(shader.unwrap())
}

#[allow(clippy::too_many_arguments)]
unsafe fn create_texture(
    device: &ID3D11Device,
    width: u32,
    height: u32,
    format: DXGI_FORMAT,
    bind_flags: u32,
    usage: D3D11_USAGE,
    cpu_access: u32,
) -> Result<ID3D11Texture2D> {
    let desc = D3D11_TEXTURE2D_DESC {
        Width: width,
        Height: height,
        MipLevels: 1,
        ArraySize: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: usage,
        BindFlags: bind_flags,
        CPUAccessFlags: cpu_access,
        MiscFlags: 0,
    };
    let mut texture: Option<ID3D11Texture2D> = None;
    device.CreateTexture2D(&desc, None, Some(&mut texture))?;
    texture.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL).into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recorder::capture;

    fn create_source(device: &ID3D11Device, pixels: &[[u8; 4]], w: u32, h: u32) -> ID3D11Texture2D {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: w,
            Height: h,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let init = D3D11_SUBRESOURCE_DATA {
            pSysMem: pixels.as_ptr() as *const _,
            SysMemPitch: w * 4,
            SysMemSlicePitch: 0,
        };
        let mut texture: Option<ID3D11Texture2D> = None;
        unsafe {
            device
                .CreateTexture2D(&desc, Some(&init), Some(&mut texture))
                .unwrap();
        }
        texture.unwrap()
    }

    #[test]
    fn converts_reference_colors() {
        let device = capture::create_d3d_device().unwrap();
        let pixels = [
            [0, 0, 0, 255],
            [255, 255, 255, 255],
            [0, 0, 255, 255],
            [0, 255, 0, 255],
            [255, 0, 0, 255],
            [128, 128, 128, 255],
        ];
        let source = create_source(&device, &pixels, 6, 1);
        let mut converter = Bgra2Nv12::new(&device, 6, 2).unwrap();
        let mut out = vec![0u8; 6 * 2 * 3 / 2];
        converter
            .convert(&source, SourceArea::full(6, 1), 1.0, out.as_mut_ptr())
            .unwrap();
        let y = |x: usize| out[x] as i32;
        let u = |x: usize| out[12 + x * 2] as i32;
        let v = |x: usize| out[12 + x * 2 + 1] as i32;
        assert!((y(0) - 16).abs() <= 1, "black Y {}", y(0));
        assert!((y(1) - 235).abs() <= 1, "white Y {}", y(1));
        assert!((y(2) - 63).abs() <= 2, "red Y {}", y(2));
        assert!((y(3) - 173).abs() <= 2, "green Y {}", y(3));
        assert!((y(4) - 32).abs() <= 2, "blue Y {}", y(4));
        assert!((u(0) - 128).abs() <= 1 && (v(0) - 128).abs() <= 1);
        assert!((u(1) - 72).abs() <= 3 && (v(1) - 133).abs() <= 3);
        assert!((u(2) - 184).abs() <= 3 && (v(2) - 123).abs() <= 3);
    }
}
