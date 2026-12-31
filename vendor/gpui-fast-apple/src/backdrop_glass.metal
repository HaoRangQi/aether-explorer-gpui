#include <metal_stdlib>
using namespace metal;

// 独立胶囊透镜：只读取本帧底板之前的场景，前景由 GPUI 随后绘制。
struct GlassInput {
    float4 bounds;
    float4 output;
    float4 look;
    float4 tint;
};

float3 behind(texture2d<float, access::sample> source, float2 point) {
    constexpr sampler linear(filter::linear, address::clamp_to_edge, coord::pixel);
    float4 color = source.sample(linear, point);
    return color.rgb + float3(0.94) * (1.0 - color.a);
}

float3 frosted(texture2d<float, access::sample> source, float2 point, float sigma) {
    float3 sum = behind(source, point) * 0.16;
    float weight = 0.16;
    for (int i = 0; i < 16; ++i) {
        float radius = sqrt((float(i) + 0.5) / 16.0) * 2.5;
        float angle = float(i) * 2.39996323;
        float share = exp(-radius * radius * 0.5);
        sum += behind(source, point + float2(cos(angle), sin(angle)) * radius * sigma) * share;
        weight += share;
    }
    return sum / weight;
}

kernel void glass_pilot(
    texture2d<float, access::sample> source [[texture(0)]],
    texture2d<float, access::write> target [[texture(1)]],
    constant GlassInput &input [[buffer(0)]],
    uint2 index [[thread_position_in_grid]]
) {
    float2 point = (float2(index) + 0.5) / input.output.xy * input.bounds.zw;
    float2 halfSize = input.bounds.zw * 0.5;
    float radius = clamp(input.look.y, 0.0, min(halfSize.x, halfSize.y));
    float2 local = point - halfSize;
    float2 q = abs(local) - halfSize + radius;
    float distance = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - radius;
    float coverage = clamp(0.5 - distance, 0.0, 1.0);
    if (coverage <= 0.0) {
        target.write(float4(0.0), index);
        return;
    }
    float2 normal = (q.x > 0.0 && q.y > 0.0) ? normalize(q) : (q.x > q.y ? float2(1, 0) : float2(0, 1));
    normal *= select(float2(-1), float2(1), local >= 0.0);
    float scale = input.output.z;
    float inset = -distance / scale;
    float ultra = input.look.x;
    float bevel = 6.5;
    float rim = pow(clamp(1.0 - inset / bevel, 0.0, 1.0), 1.7);
    float2 offset = ultra * (normal * rim * 7.5 * scale + local * 0.025);
    float2 at = input.bounds.xy + point - offset;
    float sigma = mix(3.5, 0.65, ultra) * scale;
    float3 color = frosted(source, at, sigma);
    float separation = 0.65 * scale * rim * ultra;
    color.r = mix(color.r, behind(source, at - normal * separation).r, 0.45 * ultra);
    color.b = mix(color.b, behind(source, at + normal * separation).b, 0.45 * ultra);
    float luma = dot(color, float3(0.2126, 0.7152, 0.0722));
    color = mix(float3(luma), color, 1.12);
    float dark = input.output.w;
    color = mix(color, mix(float3(1.0), float3(0.04, 0.055, 0.065), dark), mix(0.07, 0.17, dark));
    color = mix(color, input.tint.rgb, input.tint.a * 0.12);
    float light = pow(max(dot(normal, normalize(float2(-0.45, -0.9))), 0.0), 1.8);
    float seam = exp(-pow((inset - 0.65) / 0.48, 2.0));
    float tail = exp(-inset / 2.2);
    color *= 1.0 - 0.22 * exp(-pow((inset - 1.5) / 0.65, 2.0));
    color = mix(color, float3(1.0), (0.23 + 0.54 * light) * seam + 0.1 * light * tail);
    target.write(float4(clamp(color, 0.0, 1.0), coverage), index);
}
