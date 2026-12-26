//! Draws each frame and puts it into the window.
//!
//! Everything is drawn onto one `Canvas`, which either paints its own pixels or only lists
//! what the GPU has to paint (see `gpu_present`).
mod windows;
mod world;

use super::{Surface, client::Client};
use crate::gpu_present::{self, Listed, Pending};
use crate::render::{self, Canvas, Page};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::{
        render_resource::{Extent3d, TextureDimension, TextureFormat},
        renderer::{RenderAdapter, RenderDevice},
    },
    window::PrimaryWindow,
};

/// The drawn frame and the image that the window shows.
#[derive(Resource)]
pub(super) struct Frame {
    pub canvas: Canvas,
    image: Handle<Image>,
    /// Draw on the GPU if it can.
    gpu: bool,
    last_time: f32,
}

/// The sprite with the frame's image.
#[derive(Component)]
pub(super) struct Screen;

impl Frame {
    pub fn new(canvas: Canvas, gpu: bool) -> Self {
        Self { canvas, image: Handle::default(), gpu, last_time: -1. }
    }

    /// Empties the canvas. True if it had to change its size.
    fn begin(&mut self, w: u32, h: u32) -> bool {
        let resized = !self.fits(w, h);
        if resized {
            let list = self.canvas.list.take();
            self.canvas = Canvas::new(w, h);
            self.canvas.list = list;
        } else {
            self.canvas.hits.clear();
            self.canvas.clip = None;
        }
        if let Some(list) = &mut self.canvas.list {
            list.clear();
        }
        resized
    }

    fn fits(&self, w: u32, h: u32) -> bool {
        (self.canvas.width, self.canvas.height) == (w, h)
    }

    /// Hands the finished canvas to the window's image.
    fn present(&mut self, resized: bool, images: &mut Assets<Image>, pending: &mut Pending) {
        let (w, h) = (self.canvas.width, self.canvas.height);
        if let Some(list) = &mut self.canvas.list {
            // Only a new size replaces the image; the GPU draws into it.
            if resized && let Some(image) = images.get_mut(&self.image) {
                *image = gpu_present::target(w, h);
            }
            let listed = Listed { image: self.image.id(), size: [w, h], frame: std::mem::take(&mut list.frame) };
            // A frame the renderer has not taken yet still holds texture changes.
            if let Some(mut earlier) = pending.0.replace(listed)
                && let Some(listed) = &mut pending.0
            {
                earlier.frame.textures.append(&mut listed.frame.textures);
                listed.frame.textures = earlier.frame.textures;
            }
        } else if let Some(image) = images.get_mut(&self.image) {
            if resized {
                *image = pixel_image(&self.canvas);
            } else {
                self.canvas.copy_pixels_to(&mut image.data);
            }
        }
    }
}

/// An image with the canvas's own pixels.
fn pixel_image(canvas: &Canvas) -> Image {
    let mut image = Image::new(
        Extent3d { width: canvas.width, height: canvas.height, depth_or_array_layers: 1 },
        TextureDimension::D2,
        canvas.pixels.clone(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

pub(super) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut frame: ResMut<Frame>,
    device: Option<Res<RenderDevice>>,
    adapter: Option<Res<RenderAdapter>>,
) {
    commands.spawn((Camera2d, Msaa::Off));
    let gpu =
        frame.gpu && device.zip(adapter).is_some_and(|(device, adapter)| gpu_present::supported(&device, &adapter));
    let image = if gpu {
        frame.canvas.list = Some(Default::default());
        gpu_present::target(frame.canvas.width, frame.canvas.height)
    } else {
        pixel_image(&frame.canvas)
    };
    println!("Drawing on the {}", if gpu { "GPU" } else { "CPU" });
    frame.image = images.add(image);
    commands.spawn((Sprite::from_image(frame.image.clone()), Screen));
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    time: Res<Time>,
    window: Surface,
    mut client: ResMut<Client>,
    mut frame: ResMut<Frame>,
    mut images: ResMut<Assets<Image>>,
    mut pending: ResMut<Pending>,
    mut sprite: Single<&mut Sprite, With<Screen>>,
    #[cfg(feature = "mod-menu")] mut mods: ResMut<crate::mod_menu::ModMenu>,
    #[cfg(target_os = "ios")] mut transform: Single<&mut Transform, With<Screen>>,
    #[cfg(target_os = "ios")] pad: Res<super::mobile::Pad>,
) {
    let (client, frame) = (&mut *client, &mut *frame);
    let now = time.elapsed_secs();
    let w = window.width().round().clamp(1., 3840.) as u32;
    let h = window.height().round().clamp(1., 2160.) as u32;
    let animated = client.page == Page::Title || client.focused.is_some();
    if frame.fits(w, h) && !client.dirty && (!animated || now - frame.last_time < 1. / 30.) {
        return;
    }
    let dt = (now - frame.last_time).clamp(0., 0.1);
    let resized = frame.begin(w, h);
    let canvas = &mut frame.canvas;
    let in_menus = client.login_screen.is_none();
    match &client.login_screen {
        Some(screen) => screen.draw(canvas, &client.resources),
        None => render::compose(canvas, &client.resources, &client.view(now), &client.secondary),
    }
    if client.page == Page::World {
        client.update_hud();
        client.draw_world(
            canvas,
            dt,
            #[cfg(feature = "mod-menu")]
            &mut mods,
        );
    }
    if in_menus {
        client.draw_popups(canvas, now);
        client.draw_dialog(canvas, now);
    }
    client.draw_login_prompts(canvas, now);
    if client.page == Page::World {
        render::message_overlay(canvas, &client.resources, &client.view(now));
    }
    #[cfg(feature = "mod-menu")]
    mods.draw_panel(canvas, &client.resources, client.connection.as_ref(), client.page == Page::World && in_menus);
    #[cfg(target_os = "ios")]
    super::mobile::paint(canvas, client, &pad);
    frame.present(resized, &mut images, &mut pending);
    #[cfg(not(target_os = "ios"))]
    {
        sprite.custom_size = Some(Vec2::new(window.width(), window.height()));
    }
    #[cfg(target_os = "ios")]
    window.present(&mut sprite, &mut transform);
    frame.last_time = now;
    // Request the final settled frame even when the world is idle.
    client.dirty = client.dialog_view.entry_offset(now) > 0.;
}

/// Wayland desktops tell a window they don't show to draw about once a second, and a synced
/// window waits for that: the game, its movement and its scripts would crawl. Without focus
/// the game runs at 60 updates a second by itself (`WinitSettings::game`), so it needs no sync.
#[cfg(target_os = "linux")]
pub(super) fn unlock_hidden_frames(mut window: Single<&mut Window, With<PrimaryWindow>>) {
    use bevy::window::PresentMode;
    let mode = if window.focused { PresentMode::Fifo } else { PresentMode::AutoNoVsync };
    if window.present_mode != mode {
        window.present_mode = mode;
    }
}
