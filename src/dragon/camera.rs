//! The camera on a dragon's back (`ClientEvents.onEntityMount`, `onCameraSetup`,
//! `IafKeybindRegistry.dragon_change_view`): getting on one's own dragon turns the camera to
//! third person behind (getting off turns it back), and in third person on a dragon it sits
//! further back by the dragon's size, by one of three views F7 steps through (the fourth,
//! view 0, is the game's own distance). Getting on sets view 2.
//!
//! The client can't read what its player rides, so the server tells it when its player gets on
//! or off their dragon.
use super::client::seen_data;
use mod_api::{CameraType, ClientHost, KeyRegistration, PayloadId, PlayerRef, Registrar, ServerHost, ToClient};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock};

const MOD: &str = crate::MOD_ID;
const KEY: &str = "dragon_change_view";

static TOKEN: OnceLock<ToClient<String>> = OnceLock::new();
// Packets for multiple local players can arrive before any of their client ticks.
#[derive(Default)]
struct View {
    riding: Option<u32>,
    request: Option<bool>,
    previous: Option<CameraType>,
    index: usize,
}

static VIEWS: LazyLock<Mutex<HashMap<u128, View>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn disconnect(player: u128) {
    VIEWS.lock().unwrap_or_else(|p| p.into_inner()).remove(&player);
}

/// How far back each view sits, times the dragon's size (its render size over 3).
const BACK: [f32; 4] = [0.0, 1.2, 3.0, 5.0];

/// At load: the server's word and the F7 key.
pub fn register(r: &mut dyn Registrar) {
    let token = r.payload_handlers().registrar("1").play_to_client_typed::<String>(
        PayloadId("iceandfire:dragon_ride".into()),
        |line, cx| {
            let player = cx.player().map_err(|e| format!("{e:?}"))?;
            let id = line.trim().parse::<i64>().unwrap_or(-1);
            let on = id >= 0;
            let mut views = VIEWS.lock().unwrap_or_else(|p| p.into_inner());
            let view = views.entry(player.uuid()).or_default();
            view.riding = on.then_some(id as u32);
            view.request = Some(on);
            Ok(())
        },
    );
    let _ = TOKEN.set(token);
    r.register_key_mapping(KeyRegistration::new(KEY, "key.keyboard.f7").label("key.dragon_change_view"));
}

/// On the server: `player` got on (`Some`) or off their dragon.
pub fn send(host: &mut dyn ServerHost, player: PlayerRef, dragon: Option<u32>) {
    if let Some(token) = TOKEN.get() {
        let line = dragon.map_or_else(|| "-1".to_string(), |d| d.to_string());
        let _ = token.send(host, player, &line);
    }
}

/// Each client tick: the camera turned as asked, and F7.
pub fn client_tick(host: &mut dyn ClientHost) {
    let Some(player) = host.local_player() else { return };
    let mut steps = 0;
    while host.consume_click(MOD, KEY) {
        steps = (steps + 1) % BACK.len();
    }
    let target = {
        let mut views = VIEWS.lock().unwrap_or_else(|p| p.into_inner());
        let Some(view) = views.get_mut(&player.uuid()) else { return };
        let target = match view.request.take() {
            Some(true) => {
                view.index = 2;
                view.previous.get_or_insert_with(|| host.camera_type());
                Some(CameraType::ThirdPersonBack)
            }
            Some(false) => view.previous.take(),
            None => None,
        };
        view.index = (view.index + steps) % BACK.len();
        target
    };
    if let Some(camera) = target {
        host.set_camera_type(camera);
    }
}

/// The third-person distance on a dragon: the player's own (4 blocks at normal size) and the
/// view's share of the dragon's size; view 0 keeps the game's.
pub fn distance(host: &dyn ClientHost, entity: &mod_api::client::camera::CameraEntity, distance: &mut f32) {
    let (id, view) = {
        let views = VIEWS.lock().unwrap_or_else(|p| p.into_inner());
        if views.is_empty() { return }
        let Some(player) = host.local_player() else { return };
        let Some(view) = views.get(&player.uuid()) else { return };
        let Some(id) = view.riding else { return };
        if view.index == 0 { return }
        (id, view.index)
    };
    let Some(data) = seen_data(id) else { return };
    let own = entity.living.map_or(4.0, |l| l.scale * l.camera_distance as f32);
    *distance = own + data.render_size() / 3.0 * BACK[view];
}
