//! 可选胶囊试点：应用持有句柄，渲染器持有 GPU 内存。
use anyhow::{Context as _, Result, ensure};
use block2::RcBlock;
use futures::channel::oneshot;
use gpui::{
    AtlasTextureId, DevicePixels, DynamicTexture, DynamicTextureId, PolychromeSprite, Scene, Size,
};
use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSString;
use objc2_metal::{
    MTLCommandBuffer, MTLCommandBufferStatus, MTLCommandEncoder, MTLCommandQueue,
    MTLComputeCommandEncoder, MTLComputePipelineState, MTLDevice, MTLLibrary, MTLPixelFormat,
    MTLSize, MTLStorageMode, MTLTexture, MTLTextureDescriptor, MTLTextureUsage,
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::{cell::RefCell, collections::HashMap, marker::PhantomData, ptr::NonNull, rc::Rc};

type Texture = Retained<ProtocolObject<dyn MTLTexture>>;

thread_local! {
    static PANES: RefCell<HashMap<DynamicTextureId, PaneState>> = RefCell::new(HashMap::new());
}

struct PaneState {
    look: GlassLook,
    dark: bool,
    style: Option<(f32, f32, [f32; 4])>,
    size: Size<DevicePixels>,
    texture: Option<Texture>,
    failed: Arc<FailureState>,
}

struct FailureState {
    failed: AtomicBool,
    notification: Mutex<Option<oneshot::Sender<()>>>,
}

/// 试点的两种光学；普通工具栏继续由原控件绘制。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlassLook {
    Frosted,
    Refractive,
}

/// 生命周期与一个胶囊相同；禁止把此纹理作为普通上传纹理更新。
pub struct GlassPane {
    texture: DynamicTexture,
    failure_notification: Option<oneshot::Receiver<()>>,
    _thread: PhantomData<Rc<()>>,
}

impl GlassPane {
    pub fn new(size: Size<DevicePixels>, look: GlassLook, dark: bool) -> Result<Self> {
        ensure!(
            i64::from(size.width.0) * i64::from(size.height.0) <= 2_097_152,
            "glass pilot pane exceeds 2 megapixels"
        );
        let texture = DynamicTexture::new_gpu(size)?;
        let (send, receive) = oneshot::channel();
        PANES.with_borrow_mut(|panes| {
            panes.insert(
                texture.id(),
                PaneState {
                    look,
                    dark,
                    style: None,
                    size,
                    texture: None,
                    failed: Arc::new(FailureState {
                        failed: AtomicBool::new(false),
                        notification: Mutex::new(Some(send)),
                    }),
                },
            );
        });
        Ok(Self {
            texture,
            failure_notification: Some(receive),
            _thread: PhantomData,
        })
    }

    /// 自绘组件使用实际设备比例和圆角；未设置时保留原胶囊的光学参数。
    pub fn set_component_style(&self, radius: f32, scale: f32, tint: [f32; 4]) {
        PANES.with_borrow_mut(|panes| {
            if let Some(pane) = panes.get_mut(&self.texture.id()) {
                pane.style = Some((radius, scale, tint));
            }
        });
    }

    pub fn texture(&self) -> DynamicTexture {
        self.texture
    }

    /// 每个实例仅订阅一次；GPU 回调唤醒 UI future，不直接访问窗口或线程局部状态。
    pub fn take_failure_notification(&mut self) -> Option<oneshot::Receiver<()>> {
        self.failure_notification.take()
    }

    pub fn failed(&self) -> bool {
        PANES.with_borrow_mut(|panes| {
            panes.get_mut(&self.texture.id()).is_none_or(|pane| {
                let failed = pane.failed.failed.load(Ordering::Acquire);
                if failed {
                    pane.texture = None;
                }
                failed
            })
        })
    }

    pub fn pending(&self) -> bool {
        PANES.with_borrow(|panes| {
            panes.get(&self.texture.id()).is_some_and(|pane| {
                !pane.failed.failed.load(Ordering::Acquire) && pane.texture.is_none()
            })
        })
    }

    /// 验收执行完成回调的错误分支，不制造真实设备故障。
    #[cfg(feature = "test-support")]
    pub fn simulate_execution_failure(&self) {
        let failed = PANES.with_borrow(|panes| panes[&self.texture.id()].failed.clone());
        std::thread::spawn(move || record_completion(&failed, MTLCommandBufferStatus::Error))
            .join()
            .unwrap();
    }
}

impl Drop for GlassPane {
    fn drop(&mut self) {
        PANES.with_borrow_mut(|panes| panes.remove(&self.texture.id()));
        self.texture.remove();
    }
}

pub(crate) fn metal_texture(id: AtlasTextureId) -> Option<Texture> {
    let id = DynamicTextureId::from_atlas_texture_id(id)?;
    PANES.with_borrow(|panes| {
        let pane = panes.get(&id)?;
        (!pane.failed.failed.load(Ordering::Acquire))
            .then(|| pane.texture.clone())
            .flatten()
    })
}

pub(crate) fn contains_pane(scene: &Scene) -> bool {
    !placements(scene).is_empty()
}

struct Placement {
    id: DynamicTextureId,
    sprite: PolychromeSprite,
    ancestors: Vec<AtlasTextureId>,
    padding: f32,
}

fn placements(scene: &Scene) -> Vec<Placement> {
    fn visit(scene: &Scene, ancestors: &mut Vec<AtlasTextureId>, output: &mut Vec<Placement>) {
        for sprite in &scene.polychrome_sprites {
            let texture = sprite.tile.texture_id;
            if let Some(id) = DynamicTextureId::from_atlas_texture_id(texture)
                && let Some(padding) = PANES.with_borrow(|panes| {
                    let pane = panes.get(&id)?;
                    let scale = pane
                        .style
                        .map_or(sprite.bounds.size.height.0 / 40., |s| s.1);
                    // 与 glass_pilot 的采样核同步：雾化 2.5×3.5；折射 7.5+2.5×0.65，
                    // 局部缩放只向内收。再留一个设备像素给线性过滤。
                    (!pane.failed.failed.load(Ordering::Acquire))
                        .then(|| (9.125 * scale).ceil() + 1.)
                })
            {
                output.push(Placement {
                    id,
                    sprite: *sprite,
                    ancestors: ancestors.clone(),
                    padding,
                });
            } else if let Some(frame) = crate::fast::rounded_clip::group(scene, texture)
                && let Some(child) = frame.content.scene()
            {
                ancestors.push(texture);
                visit(child, ancestors, output);
                ancestors.pop();
            }
        }
    }
    let mut output = Vec::new();
    visit(scene, &mut Vec::new(), &mut output);
    output
}

/// 仅供试点验收，统计当前 UI 线程持有的胶囊及输出纹理字节。
#[cfg(feature = "test-support")]
pub fn residency() -> (usize, usize) {
    PANES.with_borrow(|panes| {
        (
            panes.len(),
            panes
                .values()
                .filter(|pane| pane.texture.is_some())
                .map(|pane| pane.size.width.0 as usize * pane.size.height.0 as usize * 4)
                .sum(),
        )
    })
}

/// 将设备执行失败注入同一完成状态，用于主窗口恢复验收。
#[cfg(feature = "test-support")]
pub fn simulate_device_error() {
    let failures: Vec<_> =
        PANES.with_borrow(|panes| panes.values().map(|pane| pane.failed.clone()).collect());
    std::thread::spawn(move || {
        for failed in failures {
            record_completion(&failed, MTLCommandBufferStatus::Error);
        }
    })
    .join()
    .unwrap();
}

/// 每个窗口最多保留一张背景纹理，关闭窗口随 renderer 释放。
#[derive(Default)]
pub(crate) struct RendererState {
    background: Option<Texture>,
    depth: Option<Texture>,
    pipeline: Option<Retained<ProtocolObject<dyn MTLComputePipelineState>>>,
}

impl RendererState {
    #[cfg(feature = "test-support")]
    pub(crate) fn capture_size(&self) -> Option<(usize, usize)> {
        self.background.as_ref().map(|t| (t.width(), t.height()))
    }

    pub(crate) fn fail(&mut self, scene: &Scene) {
        self.background = None;
        self.depth = None;
        let placements = placements(scene);
        PANES.with_borrow_mut(|panes| {
            for placement in placements {
                if let Some(pane) = panes.get_mut(&placement.id) {
                    record_completion(&pane.failed, MTLCommandBufferStatus::Error);
                    pane.texture = None;
                }
            }
        });
    }

    pub(crate) fn prepare(
        &mut self,
        renderer: &mut crate::metal_renderer::MetalRenderer,
        scene: &Scene,
        viewport: Size<DevicePixels>,
    ) -> Result<()> {
        let placements = placements(scene);
        if placements.is_empty() {
            self.background = None;
            self.depth = None;
            return Ok(());
        }
        ensure!(
            i64::from(viewport.width.0) * i64::from(viewport.height.0) <= 8_388_608,
            "glass pilot backdrop exceeds 8 megapixels"
        );
        if self.pipeline.is_none() {
            let library = renderer
                .device
                .newLibraryWithSource_options_error(
                    &NSString::from_str(include_str!("backdrop_glass.metal")),
                    None,
                )
                .context("compiling glass pilot shader")?;
            let function = library
                .newFunctionWithName(&NSString::from_str("glass_pilot"))
                .context("finding glass pilot kernel")?;
            self.pipeline = Some(
                renderer
                    .device
                    .newComputePipelineStateWithFunction_error(&function)
                    .context("creating glass pilot pipeline")?,
            );
        }
        // 每窗复用最大宽高的单张底板，原点取整并贴住窗口边界，保持 clamp_to_edge。
        let mut extent = gpui::size(DevicePixels(1), DevicePixels(1));
        for p in &placements {
            let span = |length: f32| (length + 2. * p.padding).ceil() as i32 + 1;
            extent.width.0 = extent
                .width
                .0
                .max(span(p.sprite.bounds.size.width.0))
                .min(viewport.width.0);
            extent.height.0 = extent
                .height
                .0
                .max(span(p.sprite.bounds.size.height.0))
                .min(viewport.height.0);
        }
        let needs_background = self.background.as_ref().is_none_or(|texture| {
            texture.width() != extent.width.0 as usize
                || texture.height() != extent.height.0 as usize
        });
        if needs_background {
            self.background = Some(new_texture(
                &renderer.device,
                extent,
                MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead,
            )?);
        }
        let background = self.background.as_ref().unwrap();
        for placement in placements {
            let id = placement.id;
            let sprite = &placement.sprite;
            let Some((look, dark, style, output, failed)) =
                PANES.with_borrow_mut(|panes| -> Result<_> {
                    let Some(pane) = panes.get_mut(&id) else {
                        return Ok(None);
                    };
                    if pane.failed.failed.load(Ordering::Acquire) {
                        pane.texture = None;
                        return Ok(None);
                    }
                    if pane.texture.is_none() {
                        pane.texture = Some(new_texture(
                            &renderer.device,
                            pane.size,
                            MTLTextureUsage::ShaderWrite | MTLTextureUsage::ShaderRead,
                        )?);
                    }
                    Ok(Some((
                        pane.look,
                        pane.dark,
                        pane.style,
                        pane.texture.as_ref().unwrap().clone(),
                        pane.failed.clone(),
                    )))
                })?
            else {
                continue;
            };

            // 按本帧绘制顺序取背景，玻璃及其后的图标均不进入采样。
            let before = scene_before_pane(scene, &placement.ancestors, sprite.order);
            let origin = [
                (sprite.bounds.origin.x.0 - placement.padding)
                    .floor()
                    .clamp(0., (viewport.width.0 - extent.width.0) as f32),
                (sprite.bounds.origin.y.0 - placement.padding)
                    .floor()
                    .clamp(0., (viewport.height.0 - extent.height.0) as f32),
            ];
            let captured = renderer.encode_region(
                &before,
                background,
                crate::metal_renderer::FrameViewport {
                    size: viewport,
                    origin,
                },
                Some(&mut self.depth),
            )?;
            observe_completion(&captured, failed.clone(), "capture");
            captured.commit();
            let commands = renderer
                .command_queue
                .commandBuffer()
                .context("creating glass pilot commands")?;
            let encoder = commands
                .computeCommandEncoder()
                .context("creating glass pilot encoder")?;
            encoder.setComputePipelineState(self.pipeline.as_ref().unwrap());
            let (radius, scale, tint) = style.unwrap_or((
                sprite.bounds.size.height.0 * 0.5,
                sprite.bounds.size.height.0 / 40.,
                [0.; 4],
            ));
            let uniforms = [
                sprite.bounds.origin.x.0 - origin[0],
                sprite.bounds.origin.y.0 - origin[1],
                sprite.bounds.size.width.0,
                sprite.bounds.size.height.0,
                output.width() as f32,
                output.height() as f32,
                scale,
                if dark { 1. } else { 0. },
                if matches!(look, GlassLook::Refractive) {
                    1.
                } else {
                    0.
                },
                radius,
                0.,
                0.,
                tint[0],
                tint[1],
                tint[2],
                tint[3],
            ];
            // Metal 复制定长 uniform，纹理与 command buffer 同寿命；无 CPU 回读。
            unsafe {
                encoder.setBytes_length_atIndex(
                    NonNull::from(&uniforms).cast(),
                    std::mem::size_of_val(&uniforms),
                    0,
                );
                encoder.setTexture_atIndex(Some(background), 0);
                encoder.setTexture_atIndex(Some(&output), 1);
                encoder.dispatchThreads_threadsPerThreadgroup(
                    MTLSize {
                        width: output.width(),
                        height: output.height(),
                        depth: 1,
                    },
                    MTLSize {
                        width: 8,
                        height: 8,
                        depth: 1,
                    },
                );
            }
            encoder.endEncoding();
            observe_completion(&commands, failed, "compute");
            commands.commit();
        }
        Ok(())
    }
}

fn record_completion(failed: &FailureState, status: MTLCommandBufferStatus) {
    if status == MTLCommandBufferStatus::Error {
        failed.failed.store(true, Ordering::Release);
        if let Some(send) = failed
            .notification
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .take()
        {
            let _ = send.send(());
        }
    }
}

fn observe_completion(
    commands: &ProtocolObject<dyn MTLCommandBuffer>,
    failed: Arc<FailureState>,
    _stage: &'static str,
) {
    #[cfg(feature = "test-support")]
    let measure = std::env::var_os("AETHER_GLASS_TIMINGS").is_some();
    let handler = RcBlock::new(
        move |commands: NonNull<ProtocolObject<dyn MTLCommandBuffer>>| {
            // Metal 保证回调参数存活；仅写状态并发送一次通知，不访问 UI 线程状态。
            let buffer = unsafe { commands.as_ref() };
            record_completion(&failed, buffer.status());
            #[cfg(feature = "test-support")]
            if measure && buffer.status() == MTLCommandBufferStatus::Completed {
                let elapsed = buffer.GPUEndTime() - buffer.GPUStartTime();
                if elapsed > 0. {
                    eprintln!("glass-gpu-us {_stage} {:.3}", elapsed * 1e6);
                }
            }
        },
    );
    // Metal 复制 block；Arc 在 GPU 完成前保持错误标记存活。
    unsafe {
        commands.addCompletedHandler(RcBlock::as_ptr(&handler));
    }
}

fn new_texture(
    device: &ProtocolObject<dyn MTLDevice>,
    size: Size<DevicePixels>,
    usage: MTLTextureUsage,
) -> Result<Texture> {
    ensure!(
        size.width.0 > 0 && size.height.0 > 0,
        "glass texture dimensions must be positive"
    );
    let descriptor = MTLTextureDescriptor::new();
    // 调用者验证了正尺寸及像素预算。
    unsafe {
        descriptor.setWidth(size.width.0 as usize);
        descriptor.setHeight(size.height.0 as usize);
    }
    descriptor.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
    descriptor.setStorageMode(MTLStorageMode::Private);
    descriptor.setUsage(usage);
    device
        .newTextureWithDescriptor(&descriptor)
        .context("allocating glass pilot texture")
}

fn scene_before(scene: &Scene, order: u32) -> Scene {
    let mut before = Scene::default();
    // 保留排序与 retained layer 的引用，避免按 primitive 类型重插导致背景顺序变化。
    macro_rules! earlier {
        ($field:ident) => {
            before.$field = scene
                .$field
                .iter()
                .take_while(|item| item.order < order)
                .cloned()
                .collect();
        };
    }
    earlier!(shadows);
    earlier!(quads);
    before.paths = scene
        .paths
        .iter()
        .take_while(|item| gpui::painted_path_key(item).0 < order)
        .cloned()
        .collect();
    earlier!(underlines);
    earlier!(monochrome_sprites);
    earlier!(subpixel_sprites);
    // shortcut: 试点胶囊相互独立；需要层叠玻璃时改为按依赖层分批合成。
    before.polychrome_sprites = scene
        .polychrome_sprites
        .iter()
        .take_while(|item| item.order < order)
        .filter(|item| {
            DynamicTextureId::from_atlas_texture_id(item.tile.texture_id)
                .is_none_or(|id| PANES.with_borrow(|panes| !panes.contains_key(&id)))
        })
        .copied()
        .collect();
    earlier!(surfaces);
    earlier!(native_views);
    before.layers.frames = scene.layers.frames.clone();
    // 已经绘制的相邻裁切组也可能含玻璃，禁止把它们反馈进本次采样。
    for sprite in &before.polychrome_sprites {
        if let Some(group) = crate::fast::rounded_clip::group(scene, sprite.tile.texture_id)
            && let Some(child) = group.content.scene()
            && let Some(frame) = before
                .layers
                .frames
                .iter_mut()
                .find(|frame| frame.key == group.key)
        {
            frame.content = scene_before(child, u32::MAX).into();
        }
    }
    before
}

fn scene_before_pane(scene: &Scene, ancestors: &[AtlasTextureId], order: u32) -> Scene {
    let Some((texture, rest)) = ancestors.split_first() else {
        return scene_before(scene, order);
    };
    let sprite = scene
        .polychrome_sprites
        .iter()
        .find(|sprite| sprite.tile.texture_id == *texture)
        .expect("pane ancestor belongs to scene");
    let group = crate::fast::rounded_clip::group(scene, *texture).expect("pane clip group");
    let child = group.content.scene().expect("pane clip content");
    let mut before = scene_before(scene, sprite.order);
    before.polychrome_sprites.push(*sprite);
    let frame = before
        .layers
        .frames
        .iter_mut()
        .find(|frame| frame.key == group.key)
        .unwrap();
    frame.content = scene_before_pane(child, rest, order).into();
    before
}
