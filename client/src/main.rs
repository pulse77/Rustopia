#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
mod area_items;
mod assets;
mod avatar;
mod avatar_animation;
mod avatar_render;
mod balloon_warz;
mod battle;
mod benchmark;
mod gpu;
mod gpu_sheets;
mod gpu_headless;
mod gpu_list;
mod gpu_present;
mod checkout;
mod control;
mod mcp;
mod daily_reward;
mod darkness;
mod dialog;
mod dialog_view;
#[cfg(test)]
mod door_collision_tests;
mod dropped_items;
mod dungeon;
mod dungeon_leaderboard;
mod dungeon_leaderboard_view;
mod dungeon_physics;
mod dungeon_shots;
mod dungeon_start;
mod dungeon_start_view;
mod dungeon_view;
mod emoticons;
mod emotes;
mod finders;
mod fish_tank;
mod hand_classes;
mod hand_emitters;
mod avatar_styles;
mod body_effects;
mod custom_items;
mod hazards;
mod interaction;
mod interaction_effects;
mod inventory;
mod item_hits;
mod items;
mod jammers;
mod links;
#[cfg(windows)]
mod live_credentials;
mod media;
#[cfg(feature = "mod-menu")]
mod mod_menu;
mod network;
mod npc_effects;
mod npc_renderers;
mod disguise;
mod furniture;
mod npcs;
mod own_punches;
mod particle_v2;
mod particles;
mod party_ui;
mod card_battle;
mod pet_battle;
mod pets;
mod prelogin;
mod projectiles;
mod protocol;
mod pve;
mod render;
mod runtime;
mod save;
mod avatar_details;
mod hit_marks;
mod step_emitters;
mod guide_popups;
mod seat_details;
mod trade_motion;
mod secondary;
mod sound;
mod steam;
mod store;
mod clothing_classes;
mod clothing_effects;
mod clothing_particles;
mod clothing_punches;
mod clothing_render;
mod class_callbacks;
mod class_emitters;
mod item_particles;
mod item_renderer;
mod auction;
mod auction_page;
mod auction_view;
mod login_prompts;
mod magplant;
mod store_details;
mod store_motion;
mod store_records;
mod server_messages;
mod small_details;
mod small_gaps;
mod access_zoom;
mod state_looks;
mod storage;
mod tile_contents;
mod tile_emitters;
mod tile_figures;
mod tile_files;
mod tile_hit_effects;
mod class_punch_poses;
mod mask_punches;
mod punch_effects;
mod punch_emitters;
mod punch_particles;
mod lightning_punch;
mod surgery;
mod swear_filter;
mod tile_extras_view;
mod tile_info;
mod title_icons;
mod text_wrap;
mod tile_machines;
mod tile_visuals;
mod look_changes;
mod more_clothes;
mod dialog_choices;
mod net_health;
mod special_deaths;
mod thrown_items;
mod transformations;
mod weapon_feedback;
mod world_details;
mod world_lock_storage;
mod weapon_punch;
mod worn_punch_types;
mod weather;
mod world;
mod world_hud;
mod world_view;
#[cfg(target_os = "ios")]
mod ios;

#[cfg(target_os = "ios")]
fn main() {
    ios::launch();
}

#[cfg(not(target_os = "ios"))]
fn main() {
    // The game starts itself again to host the sign-in window: GTK needs a main
    // thread of its own.
    #[cfg(target_os = "linux")]
    if std::env::args().nth(1).as_deref() == Some(network::auth::web_login::platform::HELPER) {
        std::process::exit(network::auth::web_login::platform::helper());
    }
    if std::env::args().nth(1).as_deref() == Some("mcp") {
        std::process::exit(match mcp::serve() {
            Ok(()) => 0,
            Err(error) => {
                eprintln!("growtopia-rs mcp: {error}");
                1
            }
        });
    }
    if let Err(error) = runtime::run(std::env::args().skip(1)) {
        eprintln!("growtopia-rs: {error}");
        std::process::exit(1);
    }
}
