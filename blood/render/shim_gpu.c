// Flattens the descriptors, callbacks and unions of wgpu-native for Blood. No decision is taken here: every value comes
// from the caller, except the ones that are the only valid choice or the default of WebGPU.
#include <stdatomic.h>
#include <stdlib.h>
#include <string.h>
#include <webgpu/wgpu.h>

static const char ink_wgsl[] = {
#embed "ink.wgsl"
};
static const char mips_wgsl[] = {
#embed "mips.wgsl"
};

static WGPUStringView text(const char *data) { return (WGPUStringView){data, WGPU_STRLEN}; }

static size_t copy(WGPUStringView from, uint8_t *out, size_t room) {
    size_t length = from.length == WGPU_STRLEN ? (from.data ? strlen(from.data) : 0) : from.length;
    if (length > room) length = room;
    if (length) memcpy(out, from.data, length);
    return length;
}

// What went wrong on a device. wgpu reports it from any call, on any thread. Never freed: a lost device may still
// report while it goes away, and only a driver reset makes another one.
typedef struct {
    atomic_uint lost;
    atomic_uint stage; // 0: empty, 1: being written, 2: ready
    size_t length;
    uint8_t message[4096];
} Faults;

static void on_lost(WGPUDevice const *device, WGPUDeviceLostReason reason, WGPUStringView message, void *faults, void *u) {
    (void)device, (void)reason, (void)message, (void)u;
    atomic_store_explicit(&((Faults *)faults)->lost, 1, memory_order_release);
}

static void on_error(WGPUDevice const *device, WGPUErrorType type, WGPUStringView message, void *user, void *u) {
    (void)device, (void)type, (void)u;
    Faults *faults = user;
    unsigned empty = 0;
    if (!atomic_compare_exchange_strong(&faults->stage, &empty, 1)) return;
    faults->length = copy(message, faults->message, sizeof faults->message);
    atomic_store_explicit(&faults->stage, 2, memory_order_release);
}

Faults *gpu_faults(void) { return calloc(1, sizeof(Faults)); }

uint32_t gpu_is_lost(Faults *faults) { return atomic_load_explicit(&faults->lost, memory_order_acquire); }

// Bytes of the first message since the last call, 0 when nothing went wrong.
size_t gpu_take_fault(Faults *faults, uint8_t *out, size_t room) {
    if (atomic_load_explicit(&faults->stage, memory_order_acquire) != 2) return 0;
    size_t length = faults->length < room ? faults->length : room;
    memcpy(out, faults->message, length);
    atomic_store_explicit(&faults->stage, 0, memory_order_release);
    return length;
}

WGPUInstance gpu_instance(uint64_t backends, uint64_t flags) {
    WGPUInstanceExtras extras = {
        .chain = {.sType = (WGPUSType)WGPUSType_InstanceExtras}, .backends = backends, .flags = flags};
    return wgpuCreateInstance(&(WGPUInstanceDescriptor){.nextInChain = &extras.chain});
}

WGPUSurface gpu_wayland_surface(WGPUInstance instance, void *display, void *surface) {
    WGPUSurfaceSourceWaylandSurface source = {
        .chain = {.sType = WGPUSType_SurfaceSourceWaylandSurface}, .display = display, .surface = surface};
    return wgpuInstanceCreateSurface(instance, &(WGPUSurfaceDescriptor){.nextInChain = &source.chain});
}

WGPUSurface gpu_xlib_surface(WGPUInstance instance, void *display, uint64_t window) {
    WGPUSurfaceSourceXlibWindow source = {
        .chain = {.sType = WGPUSType_SurfaceSourceXlibWindow}, .display = display, .window = window};
    return wgpuInstanceCreateSurface(instance, &(WGPUSurfaceDescriptor){.nextInChain = &source.chain});
}

WGPUSurface gpu_win32_surface(WGPUInstance instance, void *module, void *window) {
    WGPUSurfaceSourceWindowsHWND source = {
        .chain = {.sType = WGPUSType_SurfaceSourceWindowsHWND}, .hinstance = module, .hwnd = window};
    return wgpuInstanceCreateSurface(instance, &(WGPUSurfaceDescriptor){.nextInChain = &source.chain});
}

WGPUSurface gpu_metal_surface(WGPUInstance instance, void *layer) {
    WGPUSurfaceSourceMetalLayer source = {.chain = {.sType = WGPUSType_SurfaceSourceMetalLayer}, .layer = layer};
    return wgpuInstanceCreateSurface(instance, &(WGPUSurfaceDescriptor){.nextInChain = &source.chain});
}

typedef struct {
    void *handle;
    uint8_t *error;
    size_t room, length;
} Answer;

static void on_adapter(WGPURequestAdapterStatus status, WGPUAdapter adapter, WGPUStringView message, void *user, void *u) {
    (void)u;
    Answer *answer = user;
    if (status == WGPURequestAdapterStatus_Success) answer->handle = adapter;
    else answer->length = copy(message, answer->error, answer->room);
}

static void on_device(WGPURequestDeviceStatus status, WGPUDevice device, WGPUStringView message, void *user, void *u) {
    (void)u;
    Answer *answer = user;
    if (status == WGPURequestDeviceStatus_Success) answer->handle = device;
    else answer->length = copy(message, answer->error, answer->room);
}

// NULL on failure, with the reason in `error`. wgpu-native answers before the request returns.
WGPUAdapter gpu_adapter(WGPUInstance instance, WGPUSurface surface, uint32_t preference, uint8_t *error, size_t room,
                        uint64_t *length) {
    Answer answer = {.error = error, .room = room};
    WGPURequestAdapterOptions options = {.powerPreference = preference, .compatibleSurface = surface};
    WGPURequestAdapterCallbackInfo info = {
        .mode = WGPUCallbackMode_AllowSpontaneous, .callback = on_adapter, .userdata1 = &answer};
    wgpuInstanceRequestAdapter(instance, &options, info);
    *length = answer.length;
    return answer.handle;
}

typedef struct {
    uint32_t side_1d, side_2d, side_3d, layers;
} Sizes;

static Sizes sizes(const WGPULimits *l) {
    return (Sizes){l->maxTextureDimension1D, l->maxTextureDimension2D, l->maxTextureDimension3D, l->maxTextureArrayLayers};
}

void gpu_adapter_sizes(WGPUAdapter adapter, Sizes *out) {
    WGPULimits limits = {0};
    wgpuAdapterGetLimits(adapter, &limits);
    *out = sizes(&limits);
}

void gpu_device_sizes(WGPUDevice device, Sizes *out) {
    WGPULimits limits = {0};
    wgpuDeviceGetLimits(device, &limits);
    *out = sizes(&limits);
}

// The limits not in `size` are the defaults of WebGPU, as an undefined limit means.
WGPUDevice gpu_device(WGPUAdapter adapter, const char *label, const uint32_t *features,
                      size_t feature_count, const Sizes *size, Faults *faults, uint8_t *error, size_t room,
                      uint64_t *length) {
    Answer answer = {.error = error, .room = room};
    WGPULimits limits = WGPU_LIMITS_INIT;
    limits.maxTextureDimension1D = size->side_1d;
    limits.maxTextureDimension2D = size->side_2d;
    limits.maxTextureDimension3D = size->side_3d;
    WGPUDeviceDescriptor descriptor = {
        .label = text(label),
        .requiredFeatureCount = feature_count,
        .requiredFeatures = (const WGPUFeatureName *)features,
        .requiredLimits = &limits,
        .deviceLostCallbackInfo = {.mode = WGPUCallbackMode_AllowSpontaneous, .callback = on_lost, .userdata1 = faults},
        .uncapturedErrorCallbackInfo = {.callback = on_error, .userdata1 = faults},
    };
    WGPURequestDeviceCallbackInfo info = {
        .mode = WGPUCallbackMode_AllowSpontaneous, .callback = on_device, .userdata1 = &answer};
    wgpuAdapterRequestDevice(adapter, &descriptor, info);
    *length = answer.length;
    return answer.handle;
}

// Writes the adapter's name and returns its length. `backend` is a WGPUBackendType.
size_t gpu_adapter_info(WGPUAdapter adapter, uint8_t *name, size_t room, uint32_t *backend) {
    WGPUAdapterInfo info = {0};
    wgpuAdapterGetInfo(adapter, &info);
    size_t length = copy(info.device, name, room);
    *backend = info.backendType;
    wgpuAdapterInfoFreeMembers(info);
    return length;
}

WGPUBuffer gpu_buffer(WGPUDevice device, const char *label, uint64_t size, uint64_t usage,
                      uint32_t mapped) {
    return wgpuDeviceCreateBuffer(device, &(WGPUBufferDescriptor){.label = text(label), .size = size,
                                                                 .usage = usage, .mappedAtCreation = mapped});
}

// Slots a mapping reports to: the caller's own numbers, then `ready` or `failed`. Never freed, like `Faults`.
atomic_uint *gpu_slots(uint64_t count) { return calloc(count, sizeof(atomic_uint)); }
uint32_t gpu_slot(atomic_uint *slots, uint64_t i) { return atomic_load_explicit(&slots[i], memory_order_acquire); }
void gpu_set_slot(atomic_uint *slots, uint64_t i, uint32_t state) {
    atomic_store_explicit(&slots[i], state, memory_order_release);
}

static void on_map(WGPUMapAsyncStatus status, WGPUStringView message, void *slot, void *states) {
    (void)message;
    uint64_t both = (uintptr_t)states;
    uint32_t state = status == WGPUMapAsyncStatus_Success ? (uint32_t)both : (uint32_t)(both >> 32);
    atomic_store_explicit((atomic_uint *)slot, state, memory_order_release);
}

void gpu_map_read(WGPUBuffer buffer, uint64_t size, atomic_uint *slots, uint64_t i, uint32_t ready, uint32_t failed) {
    WGPUBufferMapCallbackInfo info = {.mode = WGPUCallbackMode_AllowSpontaneous,
                                      .callback = on_map,
                                      .userdata1 = &slots[i],
                                      .userdata2 = (void *)(uintptr_t)((uint64_t)failed << 32 | ready)};
    wgpuBufferMapAsync(buffer, WGPUMapMode_Read, 0, size, info);
}

// False when the range is not mapped.
bool gpu_read_mapped(WGPUBuffer buffer, uint64_t offset, uint8_t *out, size_t size) {
    const void *from = wgpuBufferGetConstMappedRange(buffer, offset, size);
    if (from) memcpy(out, from, size);
    return from != NULL;
}

bool gpu_write_mapped(WGPUBuffer buffer, const void *data, uint64_t size) {
    void *to = wgpuBufferGetMappedRange(buffer, 0, size);
    if (to) memcpy(to, data, size);
    return to != NULL;
}

WGPUQuerySet gpu_timestamps(WGPUDevice device, const char *label, uint32_t count) {
    return wgpuDeviceCreateQuerySet(device, &(WGPUQuerySetDescriptor){.label = text(label),
                                                                     .type = WGPUQueryType_Timestamp, .count = count});
}

uint64_t gpu_submit(WGPUQueue queue, WGPUCommandEncoder encoder);

WGPUTexture gpu_texture(WGPUDevice device, const char *label, uint32_t width, uint32_t height,
                        uint32_t layers, uint32_t levels, uint32_t format, uint64_t usage) {
    return wgpuDeviceCreateTexture(device, &(WGPUTextureDescriptor){.label = text(label),
                                                                   .usage = usage,
                                                                   .dimension = WGPUTextureDimension_2D,
                                                                   .size = {width, height, layers},
                                                                   .format = format,
                                                                   .mipLevelCount = levels,
                                                                   .sampleCount = 1});
}

// UINT32_MAX levels or layers: all of them. Format and dimension 0: the texture's own.
WGPUTextureView gpu_view(WGPUTexture texture, uint32_t format, uint32_t dimension, uint32_t level, uint32_t levels,
                         uint32_t layer, uint32_t layers) {
    return wgpuTextureCreateView(texture, &(WGPUTextureViewDescriptor){.format = format,
                                                                      .dimension = dimension,
                                                                      .baseMipLevel = level,
                                                                      .mipLevelCount = levels,
                                                                      .baseArrayLayer = layer,
                                                                      .arrayLayerCount = layers,
                                                                      .aspect = WGPUTextureAspect_All});
}

void gpu_write_texture(WGPUQueue queue, WGPUTexture texture, uint32_t layer, const uint8_t *texels, size_t size,
                       uint32_t bytes_per_row, uint32_t width, uint32_t height) {
    WGPUTexelCopyTextureInfo to = {.texture = texture, .origin = {0, 0, layer}, .aspect = WGPUTextureAspect_All};
    WGPUTexelCopyBufferLayout layout = {.bytesPerRow = bytes_per_row, .rowsPerImage = height};
    wgpuQueueWriteTexture(queue, &to, texels, size, &layout, &(WGPUExtent3D){width, height, 1});
}

// Fills the strips of tiles of a BC7 texture that have something on them. `places` says where, as `place` in
// atlas_image.blood packs it. False when there is no memory for it.
bool gpu_write_tiles(WGPUDevice device, WGPUQueue queue, WGPUTexture texture, uint32_t side, const uint64_t *places,
                     size_t count, const uint8_t *blocks, size_t size) {
    if (count == 0) return true;
    // Without MapWrite, wgpu fills a staging buffer and copies it to a second one on the GPU. That one does not fit beside
    // the atlas in the first 128 MB wgpu reserves, so it reserves 256 MB more, which the vertices then hold for good.
    WGPUBuffer buffer = gpu_buffer(device, "tiles", size, WGPUBufferUsage_CopySrc | WGPUBufferUsage_MapWrite, true);
    void *to = wgpuBufferGetMappedRange(buffer, 0, size);
    if (to) memcpy(to, blocks, size);
    wgpuBufferUnmap(buffer);
    uint32_t width = wgpuTextureGetWidth(texture), height = wgpuTextureGetHeight(texture);
    WGPUCommandEncoder encoder = wgpuDeviceCreateCommandEncoder(device, NULL);
    uint64_t offset = 0;
    for (size_t i = 0; to && i < count; i++) {
        uint32_t level = places[i] >> 56, layer = places[i] >> 48 & 0xff, length = (places[i] & 0xffff) * side;
        uint32_t x = (places[i] >> 16 & 0xffff) * side, y = (places[i] >> 32 & 0xffff) * side;
        // The smallest levels still fill whole blocks of 4 texels.
        uint32_t right = ((width >> level) + 3) / 4 * 4, bottom = ((height >> level) + 3) / 4 * 4;
        WGPUTexelCopyBufferInfo from = {
            .layout = {.offset = offset, .bytesPerRow = length * 4, .rowsPerImage = side / 4}, .buffer = buffer};
        offset += (uint64_t)length * side;
        if (x >= right || y >= bottom || offset > size) continue;
        WGPUTexelCopyTextureInfo into = {
            .texture = texture, .mipLevel = level, .origin = {x, y, layer}, .aspect = WGPUTextureAspect_All};
        wgpuCommandEncoderCopyBufferToTexture(
            encoder, &from, &into,
            &(WGPUExtent3D){right - x < length ? right - x : length, bottom - y < side ? bottom - y : side, 1});
    }
    gpu_submit(queue, encoder);
    wgpuBufferRelease(buffer);
    return to != NULL;
}

void gpu_copy_texture(WGPUCommandEncoder encoder, WGPUTexture texture, WGPUBuffer buffer, uint32_t bytes_per_row,
                      uint32_t width, uint32_t height) {
    WGPUTexelCopyTextureInfo from = {.texture = texture, .aspect = WGPUTextureAspect_All};
    WGPUTexelCopyBufferInfo to = {
        .layout = {.bytesPerRow = bytes_per_row, .rowsPerImage = WGPU_COPY_STRIDE_UNDEFINED}, .buffer = buffer};
    wgpuCommandEncoderCopyTextureToBuffer(encoder, &from, &to, &(WGPUExtent3D){width, height, 1});
}

WGPUSampler gpu_sampler(WGPUDevice device, const char *label, uint32_t address, uint32_t filter,
                        uint32_t mips, uint32_t anisotropy) {
    return wgpuDeviceCreateSampler(device, &(WGPUSamplerDescriptor){.label = text(label),
                                                                   .addressModeU = address,
                                                                   .addressModeV = address,
                                                                   .addressModeW = WGPUAddressMode_ClampToEdge,
                                                                   .magFilter = filter,
                                                                   .minFilter = filter,
                                                                   .mipmapFilter = mips,
                                                                   .lodMinClamp = 0.0f,
                                                                   .lodMaxClamp = 32.0f,
                                                                   .maxAnisotropy = anisotropy});
}

// One binding of a layout: only the member that applies is not 0.
typedef struct {
    uint32_t binding, buffer, sampler, sample, dimension;
} Slot;

WGPUBindGroupLayout gpu_layout(WGPUDevice device, const char *label, uint64_t visibility,
                               const Slot *slots, size_t count) {
    WGPUBindGroupLayoutEntry entries[8] = {0};
    if (count > 8) abort();
    for (size_t i = 0; i < count; i++) {
        entries[i].binding = slots[i].binding;
        entries[i].visibility = visibility;
        entries[i].buffer.type = slots[i].buffer;
        entries[i].sampler.type = slots[i].sampler;
        entries[i].texture.sampleType = slots[i].sample;
        entries[i].texture.viewDimension = slots[i].dimension;
    }
    return wgpuDeviceCreateBindGroupLayout(
        device, &(WGPUBindGroupLayoutDescriptor){
                    .label = text(label), .entryCount = count, .entries = entries});
}

// One bound resource: only one of the three handles is not NULL.
typedef struct {
    uint64_t binding;
    WGPUBuffer buffer;
    WGPUSampler sampler;
    WGPUTextureView view;
} Resource;

WGPUBindGroup gpu_bind_group(WGPUDevice device, const char *label, WGPUBindGroupLayout layout,
                             const Resource *resources, size_t count) {
    WGPUBindGroupEntry entries[8] = {0};
    if (count > 8) abort();
    for (size_t i = 0; i < count; i++) {
        entries[i].binding = (uint32_t)resources[i].binding;
        entries[i].buffer = resources[i].buffer;
        entries[i].size = WGPU_WHOLE_SIZE;
        entries[i].sampler = resources[i].sampler;
        entries[i].textureView = resources[i].view;
    }
    return wgpuDeviceCreateBindGroup(
        device, &(WGPUBindGroupDescriptor){
                    .label = text(label), .layout = layout, .entryCount = count, .entries = entries});
}

WGPUPipelineLayout gpu_pipeline_layout(WGPUDevice device, const char *label,
                                       WGPUBindGroupLayout layout) {
    return wgpuDeviceCreatePipelineLayout(
        device, &(WGPUPipelineLayoutDescriptor){
                    .label = text(label), .bindGroupLayoutCount = 1, .bindGroupLayouts = &layout});
}

static WGPUShaderModule shader(WGPUDevice device, const char *label, const char *code, size_t length) {
    WGPUShaderSourceWGSL source = {.chain = {.sType = WGPUSType_ShaderSourceWGSL}, .code = {code, length}};
    return wgpuDeviceCreateShaderModule(
        device, &(WGPUShaderModuleDescriptor){.nextInChain = &source.chain, .label = text(label)});
}

WGPUShaderModule gpu_ink_shader(WGPUDevice device) { return shader(device, "ink.wgsl", ink_wgsl, sizeof ink_wgsl); }
WGPUShaderModule gpu_mips_shader(WGPUDevice device) { return shader(device, "mips.wgsl", mips_wgsl, sizeof mips_wgsl); }

typedef struct {
    uint32_t location, format, offset;
} Attribute;

typedef struct {
    uint32_t operation, source, target;
} Blend;

// A NULL layout is derived from the shader. No attribute: no vertex buffer. No blend: the paint replaces what is there.
// Otherwise `blend` holds two, for the colour and the alpha.
WGPURenderPipeline gpu_pipeline(WGPUDevice device, const char *label, WGPUPipelineLayout layout,
                                WGPUShaderModule module, const char *vertex,
                                const char *fragment, const Attribute *attributes,
                                size_t count, uint64_t stride, uint32_t format, const Blend *blend, size_t blend_count) {
    WGPUVertexAttribute flat[8] = {0};
    if (count > 8 || (blend_count != 0 && blend_count != 2)) abort();
    for (size_t i = 0; i < count; i++) {
        flat[i].format = attributes[i].format;
        flat[i].offset = attributes[i].offset;
        flat[i].shaderLocation = attributes[i].location;
    }
    WGPUVertexBufferLayout buffer = {
        .stepMode = WGPUVertexStepMode_Vertex, .arrayStride = stride, .attributeCount = count, .attributes = flat};
    WGPUBlendState state;
    if (blend_count) {
        state.color = (WGPUBlendComponent){blend[0].operation, blend[0].source, blend[0].target};
        state.alpha = (WGPUBlendComponent){blend[1].operation, blend[1].source, blend[1].target};
    }
    WGPUColorTargetState target = {
        .format = format, .blend = blend_count ? &state : NULL, .writeMask = WGPUColorWriteMask_All};
    WGPUFragmentState paint = {
        .module = module, .entryPoint = text(fragment), .targetCount = 1, .targets = &target};
    WGPURenderPipelineDescriptor descriptor = {
        .label = text(label),
        .layout = layout,
        .vertex = {.module = module,
                   .entryPoint = text(vertex),
                   .bufferCount = count ? 1 : 0,
                   .buffers = count ? &buffer : NULL},
        .primitive = {.topology = WGPUPrimitiveTopology_TriangleList,
                      .frontFace = WGPUFrontFace_CCW,
                      .cullMode = WGPUCullMode_None},
        .multisample = {.count = 1, .mask = UINT32_MAX},
        .fragment = &paint,
    };
    return wgpuDeviceCreateRenderPipeline(device, &descriptor);
}

// Clears the target, then draws on it. `timestamps` may be NULL. Otherwise the pass writes queries `first` and the next.
WGPURenderPassEncoder gpu_begin_pass(WGPUCommandEncoder encoder, const char *label,
                                     WGPUTextureView target, double r, double g, double b, double a,
                                     WGPUQuerySet timestamps, uint32_t first) {
    WGPURenderPassColorAttachment attachment = {.view = target,
                                                .depthSlice = WGPU_DEPTH_SLICE_UNDEFINED,
                                                .loadOp = WGPULoadOp_Clear,
                                                .storeOp = WGPUStoreOp_Store,
                                                .clearValue = {r, g, b, a}};
    WGPUPassTimestampWrites writes = {
        .querySet = timestamps, .beginningOfPassWriteIndex = first, .endOfPassWriteIndex = first + 1};
    WGPURenderPassDescriptor descriptor = {.label = text(label),
                                           .colorAttachmentCount = 1,
                                           .colorAttachments = &attachment,
                                           .timestampWrites = timestamps ? &writes : NULL};
    return wgpuCommandEncoderBeginRenderPass(encoder, &descriptor);
}

// Consumes the encoder. The index is what `wgpuDevicePoll` waits for.
uint64_t gpu_submit(WGPUQueue queue, WGPUCommandEncoder encoder) {
    WGPUCommandBuffer commands = wgpuCommandEncoderFinish(encoder, NULL);
    wgpuCommandEncoderRelease(encoder);
    uint64_t index = wgpuQueueSubmitForIndex(queue, 1, &commands);
    wgpuCommandBufferRelease(commands);
    return index;
}

typedef struct {
    uint32_t formats, modes;
} Counts;

// Lists the formats and the present modes of a surface, as many as fit.
void gpu_capabilities(WGPUSurface surface, WGPUAdapter adapter, uint32_t *formats, size_t format_room, uint32_t *modes,
                      size_t mode_room, Counts *counts) {
    WGPUSurfaceCapabilities offered = {0};
    wgpuSurfaceGetCapabilities(surface, adapter, &offered);
    counts->formats = (uint32_t)(offered.formatCount < format_room ? offered.formatCount : format_room);
    counts->modes = (uint32_t)(offered.presentModeCount < mode_room ? offered.presentModeCount : mode_room);
    for (uint32_t i = 0; i < counts->formats; i++) formats[i] = offered.formats[i];
    for (uint32_t i = 0; i < counts->modes; i++) modes[i] = offered.presentModes[i];
    wgpuSurfaceCapabilitiesFreeMembers(offered);
}

void gpu_configure(WGPUSurface surface, WGPUDevice device, uint32_t format, uint32_t view_format, uint32_t width,
                   uint32_t height, uint32_t mode, uint32_t latency) {
    WGPUSurfaceConfigurationExtras extras = {
        .chain = {.sType = (WGPUSType)WGPUSType_SurfaceConfigurationExtras}, .desiredMaximumFrameLatency = latency};
    WGPUTextureFormat other = view_format;
    WGPUSurfaceConfiguration configuration = {.nextInChain = &extras.chain,
                                              .device = device,
                                              .format = format,
                                              .usage = WGPUTextureUsage_RenderAttachment,
                                              .width = width,
                                              .height = height,
                                              .viewFormatCount = format == view_format ? 0 : 1,
                                              .viewFormats = &other,
                                              .alphaMode = WGPUCompositeAlphaMode_Auto,
                                              .presentMode = mode};
    wgpuSurfaceConfigure(surface, &configuration);
}

// The texture is NULL unless the status says success.
WGPUTexture gpu_acquire(WGPUSurface surface, uint32_t *status) {
    WGPUSurfaceTexture current = {0};
    wgpuSurfaceGetCurrentTexture(surface, &current);
    *status = current.status;
    return current.texture;
}
