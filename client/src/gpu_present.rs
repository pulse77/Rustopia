//! Draws the game's recorded frame into the image its window sprite shows.
use crate::{
    gpu::{FORMAT, Painter},
    gpu_list::Frame,
};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::{
        ExtractSchedule, MainWorld, Render, RenderApp, RenderSystems,
        render_asset::RenderAssets,
        render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
        renderer::{RenderAdapter, RenderDevice, RenderQueue},
        texture::GpuImage,
    },
    tasks::block_on,
};

/// The frame the game last listed, on its way to the render world.
#[derive(Resource, Default)]
pub struct Pending(pub Option<Listed>);

pub struct Listed {
    pub image: AssetId<Image>,
    pub size: [u32; 2],
    pub frame: Frame,
}

/// The image the GPU draws into: sRGB to show, drawn through its plain view.
pub fn target(width: u32, height: u32) -> Image {
    let mut image = Image::new_uninit(
        Extent3d { width, height, depth_or_array_layers: 1 },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.usage |= TextureUsages::RENDER_ATTACHMENT;
    image.texture_descriptor.view_formats = &[TextureFormat::Rgba8Unorm];
    image.sampler = ImageSampler::linear();
    image
}

/// Whether the GPU can draw the game. A software adapter is left to the CPU canvas, which
/// is quicker than emulating a GPU.
pub fn supported(device: &RenderDevice, adapter: &RenderAdapter) -> bool {
    let info = adapter.get_info();
    if info.device_type == wgpu::DeviceType::Cpu
        || !adapter.get_downlevel_capabilities().flags.contains(wgpu::DownlevelFlags::VIEW_FORMATS)
    {
        return false;
    }
    let device = device.wgpu_device();
    device.push_error_scope(wgpu::ErrorFilter::Validation);
    drop(Painter::new(device));
    match block_on(device.pop_error_scope()) {
        None => true,
        Some(error) => {
            eprintln!("GPU drawing is unavailable: {error}");
            false
        }
    }
}

#[derive(Resource, Default)]
struct Queued {
    painter: Option<Painter>,
    /// Waits here while its image is not on the GPU yet.
    listed: Option<Listed>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Pending>();
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render
            .init_resource::<Queued>()
            .add_systems(ExtractSchedule, extract)
            .add_systems(Render, paint.in_set(RenderSystems::PrepareResources));
    }
}

fn extract(mut main: ResMut<MainWorld>, mut queued: ResMut<Queued>) {
    let Some(mut listed) = main.get_resource_mut::<Pending>().and_then(|mut p| p.0.take()) else {
        return;
    };
    // A frame that was never drawn still carries textures the next one relies on.
    if let Some(mut earlier) = queued.listed.take() {
        earlier.frame.textures.append(&mut listed.frame.textures);
        listed.frame.textures = earlier.frame.textures;
    }
    queued.listed = Some(listed);
}

fn paint(
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    images: Res<RenderAssets<GpuImage>>,
    mut queued: ResMut<Queued>,
) {
    let Queued { painter, listed } = &mut *queued;
    let Some(current) = listed else {
        return;
    };
    let painter = painter.get_or_insert_with(|| Painter::new(device.wgpu_device()));
    let ops = std::mem::take(&mut current.frame.textures);
    painter.textures(device.wgpu_device(), &queue, ops);
    let Some(image) = images.get(current.image) else {
        return;
    };
    let size = image.texture.size();
    if [size.width, size.height] != current.size {
        return;
    }
    let view = image.texture.create_view(&wgpu::TextureViewDescriptor { format: Some(FORMAT), ..Default::default() });
    painter.paint(device.wgpu_device(), &queue, &current.frame, &view, current.size);
    *listed = None;
}
