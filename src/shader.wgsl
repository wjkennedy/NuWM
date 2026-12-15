struct VertexInput { @location(0) position: vec2<f32>, @location(1) color: vec4<f32> };
struct VertexOutput { @builtin(position) position: vec4<f32>, @location(0) color: vec4<f32> };
@vertex fn vs_main(v: VertexInput) -> VertexOutput { var o: VertexOutput; o.position=vec4<f32>(v.position,0.0,1.0); o.color=v.color; return o; }
@fragment fn fs_main(v: VertexOutput) -> @location(0) vec4<f32> { return v.color; }
