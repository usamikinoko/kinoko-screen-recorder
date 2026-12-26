cbuffer Params : register(b0) {
    float4 SourceRect;
    float4 SourceSize;
    float4 OutputSize;
    float Saturation;
    float3 Padding;
};

Texture2D<float4> SourceTexture : register(t0);
SamplerState LinearSampler : register(s0);

struct VSOut {
    float4 Position : SV_Position;
};

VSOut VSMain(uint vertexId : SV_VertexID) {
    float2 uv = float2((vertexId << 1) & 2, vertexId & 2);
    VSOut output;
    output.Position = float4(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    return output;
}

void SampleYCbCr(VSOut input, out float outY, out float2 outUv) {
    float2 frameUv = input.Position.xy / OutputSize.xy;
    float2 sourcePixel = SourceRect.xy + frameUv * SourceRect.zw;
    float2 sampleUv = sourcePixel / SourceSize.xy;
    float3 rgb = SourceTexture.Sample(LinearSampler, sampleUv).rgb;
    float luma = dot(rgb, float3(0.2126, 0.7152, 0.0722));
    float cb = (rgb.b - luma) / 1.8556 * Saturation;
    float cr = (rgb.r - luma) / 1.5748 * Saturation;
    outY = saturate((16.0 + 219.0 * luma) / 255.0);
    outUv = saturate(float2((128.0 + 224.0 * cb) / 255.0, (128.0 + 224.0 * cr) / 255.0));
}

float PSY(VSOut input) : SV_Target0 {
    float y;
    float2 uv;
    SampleYCbCr(input, y, uv);
    return y;
}

float2 PSUV(VSOut input) : SV_Target0 {
    float y;
    float2 uv;
    SampleYCbCr(input, y, uv);
    return uv;
}
