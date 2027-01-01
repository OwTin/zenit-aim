#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use discord_rich_presence::{activity, DiscordIpc, DiscordIpcClient};
use macroquad::prelude::*;
use rodio::{buffer::SamplesBuffer, Decoder, OutputStream, Sink, Source};
use std::io::Cursor;
use std::sync::{mpsc, OnceLock};

#[cfg(windows)]
#[link(name = "winmm")]
extern "system" {
    fn PlaySoundA(psz_sound: *const u8, hmod: *mut std::ffi::c_void, fdw_sound: u32) -> i32;
}

fn play_wav_winmm(bytes: &[u8]) {
    #[cfg(windows)]
    unsafe {
        // SND_ASYNC (0x0001) | SND_MEMORY (0x0004) | SND_NODEFAULT (0x0002)
        PlaySoundA(bytes.as_ptr(), std::ptr::null_mut(), 0x0001 | 0x0004 | 0x0002);
    }
}

enum AudioCmd {
    PlayHit(usize, f32),
    SetMusicVol(f32),
}

static UI_FONT: OnceLock<Option<Font>> = OnceLock::new();

fn ui_text(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let font = UI_FONT.get().and_then(|f| f.as_ref());
    draw_text_ex(
        text,
        x,
        y,
        TextParams {
            font,
            font_size: size as u16,
            color,
            ..Default::default()
        },
    );
}

fn ui_measure(text: &str, size: f32) -> TextDimensions {
    let font = UI_FONT.get().and_then(|f| f.as_ref());
    measure_text(text, font, size as u16, 1.0)
}

#[derive(Clone, Copy, PartialEq)]
enum Category {
    Flicking,
    Tracking,
    TargetSwitching,
    Cognition,
}

impl Category {
    fn all() -> [Category; 4] {
        [
            Category::Flicking,
            Category::Tracking,
            Category::TargetSwitching,
            Category::Cognition,
        ]
    }

    fn label(&self) -> &'static str {
        match self {
            Category::Flicking => "Flicking",
            Category::Tracking => "Tracking",
            Category::TargetSwitching => "Target Switching",
            Category::Cognition => "Cognicion / Otros",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Scenario {
    // Flicking (12)
    Gridshot,
    Sixshot,
    Spidershot,
    Microshot,
    MicroGridshot,
    Motionshot,
    Reflexshot,
    Scattershot,
    Headshot,
    Multilinetrace,
    Angleshot,
    Twoshot,
    // Tracking (12)
    Strafetrack,
    Spheretrack,
    Reactivetrack,
    Arctrack,
    Startrack,
    Microstartrack,
    Circletrack,
    Freetrack,
    Motiontrack,
    Strafeshot,
    Circleshot,
    Ninjashot,
    // Target Switching (6)
    Switchtrack,
    AimlabsSwitching,
    VtDotTS,
    VtBerryTS,
    VtAdjustshot,
    VtMiniphase,
    // Cognicion, Percepcion y Otros (9)
    Decisionshot,
    Detection,
    Pentakill,
    Freeplaytc,
    Supershot,
    Speedshot,
    Ghostshot,
    Pianoshot,
    Doubleshot,
}

impl Scenario {
    fn by_category(cat: Category) -> &'static [Scenario] {
        match cat {
            Category::Flicking => &[
                Scenario::Gridshot,
                Scenario::Sixshot,
                Scenario::Spidershot,
                Scenario::Microshot,
                Scenario::MicroGridshot,
                Scenario::Motionshot,
                Scenario::Reflexshot,
                Scenario::Scattershot,
                Scenario::Headshot,
                Scenario::Multilinetrace,
                Scenario::Angleshot,
                Scenario::Twoshot,
            ],
            Category::Tracking => &[
                Scenario::Strafetrack,
                Scenario::Spheretrack,
                Scenario::Reactivetrack,
                Scenario::Arctrack,
                Scenario::Startrack,
                Scenario::Microstartrack,
                Scenario::Circletrack,
                Scenario::Freetrack,
                Scenario::Motiontrack,
                Scenario::Strafeshot,
                Scenario::Circleshot,
                Scenario::Ninjashot,
            ],
            Category::TargetSwitching => &[
                Scenario::Switchtrack,
                Scenario::AimlabsSwitching,
                Scenario::VtDotTS,
                Scenario::VtBerryTS,
                Scenario::VtAdjustshot,
                Scenario::VtMiniphase,
            ],
            Category::Cognition => &[
                Scenario::Decisionshot,
                Scenario::Detection,
                Scenario::Pentakill,
                Scenario::Freeplaytc,
                Scenario::Supershot,
                Scenario::Speedshot,
                Scenario::Ghostshot,
                Scenario::Pianoshot,
                Scenario::Doubleshot,
            ],
        }
    }

    fn label(&self) -> &'static str {
        match self {
            Scenario::Gridshot => "Gridshot",
            Scenario::Sixshot => "Sixshot",
            Scenario::Spidershot => "Spidershot",
            Scenario::Microshot => "Microshot",
            Scenario::MicroGridshot => "Micro Gridshot",
            Scenario::Motionshot => "Motionshot",
            Scenario::Reflexshot => "Reflexshot",
            Scenario::Scattershot => "Scattershot",
            Scenario::Headshot => "Headshot",
            Scenario::Multilinetrace => "Multilinetrace",
            Scenario::Angleshot => "Angleshot",
            Scenario::Twoshot => "Twoshot",
            Scenario::Strafetrack => "Strafetrack",
            Scenario::Spheretrack => "Spheretrack",
            Scenario::Reactivetrack => "Reactivetrack",
            Scenario::Arctrack => "Arctrack",
            Scenario::Startrack => "Startrack",
            Scenario::Microstartrack => "Microstartrack",
            Scenario::Circletrack => "Circletrack",
            Scenario::Freetrack => "Freetrack",
            Scenario::Motiontrack => "Motiontrack",
            Scenario::Strafeshot => "Strafeshot",
            Scenario::Circleshot => "Circleshot",
            Scenario::Ninjashot => "Ninjashot",
            Scenario::Switchtrack => "Switchtrack",
            Scenario::AimlabsSwitching => "Aimlabs Switching",
            Scenario::VtDotTS => "VT DotTS",
            Scenario::VtBerryTS => "VT berryTS",
            Scenario::VtAdjustshot => "VT Adjustshot",
            Scenario::VtMiniphase => "VT Miniphase",
            Scenario::Decisionshot => "Decisionshot",
            Scenario::Detection => "Detection",
            Scenario::Pentakill => "Pentakill",
            Scenario::Freeplaytc => "Freeplaytc",
            Scenario::Supershot => "Supershot",
            Scenario::Speedshot => "Speedshot",
            Scenario::Ghostshot => "Ghostshot",
            Scenario::Pianoshot => "Pianoshot",
            Scenario::Doubleshot => "Doubleshot",
        }
    }

    fn is_tracking(&self) -> bool {
        matches!(
            self,
            Scenario::Strafetrack
                | Scenario::Spheretrack
                | Scenario::Reactivetrack
                | Scenario::Arctrack
                | Scenario::Startrack
                | Scenario::Microstartrack
                | Scenario::Circletrack
                | Scenario::Freetrack
                | Scenario::Motiontrack
        )
    }

    fn is_switching(&self) -> bool {
        matches!(
            self,
            Scenario::Switchtrack
                | Scenario::AimlabsSwitching
                | Scenario::VtDotTS
                | Scenario::VtBerryTS
                | Scenario::VtAdjustshot
                | Scenario::VtMiniphase
        )
    }

    fn has_gravity(&self) -> bool {
        matches!(
            self,
            Scenario::Arctrack
                | Scenario::Ninjashot
                | Scenario::VtBerryTS
                | Scenario::Ghostshot
        )
    }
}

#[derive(Clone, Copy, PartialEq)]
enum GameProfile {
    Cs2,
    Valorant,
    ApexLegends,
    TheFinals,
    Fortnite,
    Warzone,
    MarvelRivals,
    ArcRaiders,
    RobRoom,
    Custom,
}

impl GameProfile {
    fn all() -> [GameProfile; 10] {
        [
            GameProfile::Cs2,
            GameProfile::Valorant,
            GameProfile::ApexLegends,
            GameProfile::TheFinals,
            GameProfile::Fortnite,
            GameProfile::Warzone,
            GameProfile::MarvelRivals,
            GameProfile::ArcRaiders,
            GameProfile::RobRoom,
            GameProfile::Custom,
        ]
    }

    fn name(&self) -> &'static str {
        match self {
            GameProfile::Cs2 => "Counter-Strike 2",
            GameProfile::Valorant => "Valorant",
            GameProfile::ApexLegends => "Apex Legends",
            GameProfile::TheFinals => "The Finals",
            GameProfile::Fortnite => "Fortnite",
            GameProfile::Warzone => "Call of Duty / Warzone",
            GameProfile::MarvelRivals => "Marvel Rivals",
            GameProfile::ArcRaiders => "ARC Raiders",
            GameProfile::RobRoom => "Rob Room (Steam)",
            GameProfile::Custom => "Personalizado",
        }
    }

    fn desc(&self) -> &'static str {
        match self {
            GameProfile::Cs2 => "Sixshot · Precision 1ra Pers.",
            GameProfile::Valorant => "Decisionshot · Reflejo + Trampas",
            GameProfile::ApexLegends => "Spheretrack · Tracking 3D",
            GameProfile::TheFinals => "Strafetrack · Strafe Rapido",
            GameProfile::Fortnite => "Gridshot 3x3 · 3ra Persona",
            GameProfile::Warzone => "Aimlabs Switching · Cambio HP",
            GameProfile::MarvelRivals => "Arctrack · Arcos Aereos 3ra",
            GameProfile::ArcRaiders => "Motiontrack · Profundidad 3ra",
            GameProfile::RobRoom => "Ninjashot · Saltos 3ra Pers.",
            GameProfile::Custom => "39 modos · 4 categorias",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Difficulty {
    Easy,
    Normal,
    Hard,
}

impl Difficulty {
    fn label(&self) -> &'static str {
        match self {
            Difficulty::Easy => "Facil",
            Difficulty::Normal => "Normal",
            Difficulty::Hard => "Dificil",
        }
    }

    fn size_mult(&self) -> f32 {
        match self {
            Difficulty::Easy => 1.35,
            Difficulty::Normal => 1.0,
            Difficulty::Hard => 0.72,
        }
    }

    fn speed_mult(&self) -> f32 {
        match self {
            Difficulty::Easy => 0.65,
            Difficulty::Normal => 1.0,
            Difficulty::Hard => 1.40,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum CameraView {
    FirstPerson,
    ThirdPerson,
}

impl CameraView {
    fn label(&self) -> &'static str {
        match self {
            CameraView::FirstPerson => "1ra Persona",
            CameraView::ThirdPerson => "3ra Persona",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum CrosshairStyle {
    Dot,
    Cross,
    CrossDot,
}

impl CrosshairStyle {
    fn label(&self) -> &'static str {
        match self {
            CrosshairStyle::Dot => "Punto",
            CrosshairStyle::Cross => "Cruz",
            CrosshairStyle::CrossDot => "Cruz+Punto",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ArenaBg {
    GreyGrid,
    PinkGalaxy,
    DarkNight,
    CustomImage,
}

#[derive(Clone, Copy, PartialEq)]
enum GraphicsQuality {
    Low,
    Medium,
    High,
}

impl GraphicsQuality {
    fn label(&self) -> &'static str {
        match self {
            GraphicsQuality::Low => "Baja (Ultra FPS)",
            GraphicsQuality::Medium => "Media",
            GraphicsQuality::High => "Alta",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum AppState {
    Welcome,
    Menu,
    Playing,
    Finished,
}

struct Target {
    pos: Vec3,
    vel: Vec3,
    radius: f32,
    hp: f32,
    max_hp: f32,
    strafe_timer: f32,
    ttl: f32,
    phase: f32,
    is_decoy: bool,
}

struct Config {
    profile: GameProfile,
    category: Category,
    scenario: Scenario,
    fov_deg: f32,
    sens_scale: f32,
    duration_sec: f32,
    fps_limit: u32,
    quality: GraphicsQuality,
    difficulty: Difficulty,
    crosshair_style: CrosshairStyle,
    crosshair_color_idx: usize,
    target_color_idx: usize, // 0 = Perfil, 1..5 = custom colors
    camera_view: CameraView,
    music_volume: f32,
    hit_sound_enabled: bool,
    hit_sound_idx: usize,
    arena_bg: ArenaBg,
    custom_bg_path: String,
    fullscreen: bool,
}

impl Config {
    fn save(&self) {
        let content = format!(
            "sens={:.2}\nfov={:.0}\nduration={:.0}\nfps={}\nquality={}\ndiff={}\nch_style={}\nch_col={}\nt_col={}\ncam={}\nmusic={:.2}\nhit_en={}\nhit_idx={}\nbg={}\nbg_path={}\nfs={}\n",
            self.sens_scale,
            self.fov_deg,
            self.duration_sec,
            self.fps_limit,
            self.quality as u8,
            self.difficulty as u8,
            self.crosshair_style as u8,
            self.crosshair_color_idx,
            self.target_color_idx,
            self.camera_view as u8,
            self.music_volume,
            if self.hit_sound_enabled { 1 } else { 0 },
            self.hit_sound_idx,
            self.arena_bg as u8,
            self.custom_bg_path,
            if self.fullscreen { 1 } else { 0 },
        );
        let _ = std::fs::write("zenit_config.txt", content);
    }

    fn load(&mut self) {
        if let Ok(txt) = std::fs::read_to_string("zenit_config.txt") {
            for line in txt.lines() {
                if let Some((k, v)) = line.split_once('=') {
                    match k {
                        "sens" => if let Ok(x) = v.parse::<f32>() { self.sens_scale = x.clamp(0.02, 6.00); },
                        "fov" => if let Ok(x) = v.parse::<f32>() { self.fov_deg = x.clamp(70.0, 120.0); },
                        "duration" => if let Ok(x) = v.parse::<f32>() { self.duration_sec = if x >= 45.0 { 60.0 } else { 30.0 }; },
                        "fps" => if let Ok(x) = v.parse::<u32>() { self.fps_limit = x; },
                        "quality" => match v {
                            "0" => self.quality = GraphicsQuality::Low,
                            "1" => self.quality = GraphicsQuality::Medium,
                            "2" => self.quality = GraphicsQuality::High,
                            _ => {}
                        },
                        "diff" => match v {
                            "0" => self.difficulty = Difficulty::Easy,
                            "1" => self.difficulty = Difficulty::Normal,
                            "2" => self.difficulty = Difficulty::Hard,
                            _ => {}
                        },
                        "ch_style" => match v {
                            "0" => self.crosshair_style = CrosshairStyle::Dot,
                            "1" => self.crosshair_style = CrosshairStyle::Cross,
                            "2" => self.crosshair_style = CrosshairStyle::CrossDot,
                            _ => {}
                        },
                        "ch_col" => if let Ok(x) = v.parse::<usize>() { self.crosshair_color_idx = x.min(3); },
                        "t_col" => if let Ok(x) = v.parse::<usize>() { self.target_color_idx = x.min(5); },
                        "cam" => self.camera_view = if v == "1" { CameraView::ThirdPerson } else { CameraView::FirstPerson },
                        "music" => if let Ok(x) = v.parse::<f32>() { self.music_volume = x.clamp(0.0, 1.0); },
                        "hit_en" => self.hit_sound_enabled = v == "1",
                        "hit_idx" => if let Ok(x) = v.parse::<usize>() { self.hit_sound_idx = x.min(3); },
                        "bg" => match v {
                            "0" => self.arena_bg = ArenaBg::GreyGrid,
                            "1" => self.arena_bg = ArenaBg::PinkGalaxy,
                            "2" => self.arena_bg = ArenaBg::DarkNight,
                            "3" => self.arena_bg = ArenaBg::CustomImage,
                            _ => {}
                        },
                        "bg_path" => self.custom_bg_path = v.to_string(),
                        "fs" => self.fullscreen = v == "1",
                        _ => {}
                    }
                }
            }
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            profile: GameProfile::Cs2,
            category: Category::Flicking,
            scenario: Scenario::Sixshot,
            fov_deg: 103.0,
            sens_scale: 0.80,
            duration_sec: 30.0,
            fps_limit: 0,
            quality: GraphicsQuality::Medium,
            difficulty: Difficulty::Normal,
            crosshair_style: CrosshairStyle::CrossDot,
            crosshair_color_idx: 0,
            target_color_idx: 0,
            camera_view: CameraView::FirstPerson,
            music_volume: 0.20,
            hit_sound_enabled: true,
            hit_sound_idx: 1,
            arena_bg: ArenaBg::GreyGrid,
            custom_bg_path: String::new(),
            fullscreen: true,
        }
    }
}

impl Config {
    fn rad_per_px(&self) -> f32 {
        self.sens_scale * 0.0008
    }
}

fn apply_profile(cfg: &mut Config, profile: GameProfile) {
    cfg.profile = profile;
    match profile {
        GameProfile::Cs2 => {
            cfg.category = Category::Flicking;
            cfg.scenario = Scenario::Sixshot;
            cfg.fov_deg = 90.0;
            cfg.camera_view = CameraView::FirstPerson;
        }
        GameProfile::Valorant => {
            cfg.category = Category::Flicking;
            cfg.scenario = Scenario::Headshot;
            cfg.fov_deg = 103.0;
            cfg.camera_view = CameraView::FirstPerson;
        }
        GameProfile::ApexLegends => {
            cfg.category = Category::Tracking;
            cfg.scenario = Scenario::Spheretrack;
            cfg.fov_deg = 110.0;
            cfg.camera_view = CameraView::FirstPerson;
        }
        GameProfile::TheFinals => {
            cfg.category = Category::Tracking;
            cfg.scenario = Scenario::Strafetrack;
            cfg.fov_deg = 103.0;
            cfg.camera_view = CameraView::FirstPerson;
        }
        GameProfile::Fortnite => {
            cfg.category = Category::Flicking;
            cfg.scenario = Scenario::Gridshot;
            cfg.fov_deg = 80.0;
            cfg.camera_view = CameraView::ThirdPerson;
        }
        GameProfile::Warzone => {
            cfg.category = Category::TargetSwitching;
            cfg.scenario = Scenario::AimlabsSwitching;
            cfg.fov_deg = 115.0;
            cfg.camera_view = CameraView::FirstPerson;
        }
        GameProfile::MarvelRivals => {
            cfg.category = Category::Tracking;
            cfg.scenario = Scenario::Arctrack;
            cfg.fov_deg = 103.0;
            cfg.camera_view = CameraView::ThirdPerson;
        }
        GameProfile::ArcRaiders => {
            cfg.category = Category::Tracking;
            cfg.scenario = Scenario::Freetrack;
            cfg.fov_deg = 103.0;
            cfg.camera_view = CameraView::ThirdPerson;
        }
        GameProfile::RobRoom => {
            cfg.category = Category::Tracking;
            cfg.scenario = Scenario::Ninjashot;
            cfg.fov_deg = 103.0;
            cfg.camera_view = CameraView::ThirdPerson;
        }
        GameProfile::Custom => {}
    }
}

fn window_conf() -> Conf {
    let mut small = [0u8; 16 * 16 * 4];
    let mut medium = [0u8; 32 * 32 * 4];
    let mut big = [0u8; 64 * 64 * 4];
    small.copy_from_slice(include_bytes!("../assets/icon16.rgba"));
    medium.copy_from_slice(include_bytes!("../assets/icon32.rgba"));
    big.copy_from_slice(include_bytes!("../assets/icon64.rgba"));

    Conf {
        window_title: "Zenit Aim".to_owned(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        fullscreen: true,
        sample_count: 1,
        icon: Some(miniquad::conf::Icon { small, medium, big }),
        platform: miniquad::conf::Platform {
            swap_interval: Some(0),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn spawn_target(cfg: &Config) -> Target {
    let spd_m = cfg.difficulty.speed_mult();
    let rad_m = cfg.difficulty.size_mult();

    let dir = if rand::gen_range(0, 2) == 0 { -1.0 } else { 1.0 };
    let max_hp = match cfg.scenario {
        Scenario::AimlabsSwitching => 25.0,
        Scenario::VtDotTS => 35.0,
        _ if cfg.scenario.is_switching() => 45.0,
        _ => 1.0,
    };

    let (x, y, z, base_r, vx, vy, vz, ttl, is_decoy) = match cfg.scenario {
        Scenario::Gridshot | Scenario::MicroGridshot => {
            let cols = [-2.4f32, 0.0, 2.4];
            let rows = [2.0f32, 3.8, 5.6];
            let c = cols[rand::gen_range(0, 3)];
            let r = rows[rand::gen_range(0, 3)];
            let rad = if cfg.scenario == Scenario::MicroGridshot { 0.34 } else { 0.80 };
            (c, r, -11.5, rad, 0.0, 0.0, 0.0, 0.0, false)
        }
        Scenario::Sixshot => (
            rand::gen_range(-6.5f32, 6.5f32),
            rand::gen_range(1.6f32, 6.2f32),
            -12.0,
            0.34,
            0.0, 0.0, 0.0, 0.0, false,
        ),
        Scenario::Headshot => (
            rand::gen_range(-7.5f32, 7.5f32),
            rand::gen_range(3.1f32, 3.5f32),
            -12.0,
            0.28,
            0.0, 0.0, 0.0, 0.0, false,
        ),
        Scenario::Spidershot => (
            0.0, 3.4, -11.5, 0.44, 0.0, 0.0, 0.0, 0.0, false,
        ),
        Scenario::Angleshot => {
            let sx = if rand::gen_range(0, 2) == 0 { -1.0 } else { 1.0 };
            (
                sx * rand::gen_range(7.0f32, 10.5f32),
                rand::gen_range(1.5f32, 6.2f32),
                -10.5,
                0.46,
                0.0, 0.0, 0.0, 0.0, false,
            )
        }
        Scenario::Scattershot => (
            rand::gen_range(-7.5f32, 7.5f32),
            rand::gen_range(1.6f32, 6.2f32),
            rand::gen_range(-13.0f32, -6.5f32),
            0.44,
            0.0, 0.0, 0.0, 0.0, false,
        ),
        Scenario::Multilinetrace => (
            rand::gen_range(-7.0f32, 7.0f32),
            rand::gen_range(2.0f32, 5.5f32),
            -11.5,
            0.40,
            0.0, 0.0, 0.0, 0.0, false,
        ),
        Scenario::Twoshot => (
            rand::gen_range(-6.0f32, 6.0f32),
            rand::gen_range(2.2f32, 5.2f32),
            -11.5,
            0.48,
            0.0, 0.0, 0.0, 0.0, false,
        ),
        Scenario::Microshot => (
            rand::gen_range(-2.0f32, 2.0f32),
            rand::gen_range(2.6f32, 4.0f32),
            -12.0,
            0.26,
            0.0, 0.0, 0.0, 0.0, false,
        ),
        Scenario::Microstartrack => (
            rand::gen_range(-2.2f32, 2.2f32),
            3.3,
            -11.0,
            0.30,
            dir * 3.8,
            rand::gen_range(-1.2f32, 1.2f32),
            0.0, 0.0, false,
        ),
        Scenario::Reflexshot | Scenario::Speedshot | Scenario::Detection => (
            rand::gen_range(-7.5f32, 7.5f32),
            rand::gen_range(1.8f32, 5.8f32),
            -11.0,
            0.42,
            0.0, 0.0, 0.0,
            if cfg.scenario == Scenario::Speedshot { 0.72 } else { 0.90 },
            false,
        ),
        Scenario::Decisionshot => {
            let decoy = rand::gen_range(0, 3) == 0;
            (
                rand::gen_range(-7.0f32, 7.0f32),
                rand::gen_range(1.8f32, 5.8f32),
                -11.0,
                0.50,
                0.0, 0.0, 0.0, 2.2, decoy,
            )
        }
        Scenario::Pianoshot | Scenario::Pentakill => (
            rand::gen_range(-7.0f32, 7.0f32),
            3.4,
            -11.5,
            0.44,
            if cfg.scenario == Scenario::Pentakill { dir * 3.6 } else { 0.0 },
            0.0, 0.0, 0.0, false,
        ),
        Scenario::Motionshot | Scenario::Strafeshot | Scenario::Freeplaytc | Scenario::Supershot | Scenario::Doubleshot => (
            rand::gen_range(-6.5f32, 6.5f32),
            rand::gen_range(2.2f32, 5.8f32),
            -11.0,
            0.48,
            dir * 5.6,
            rand::gen_range(-1.8f32, 1.8f32),
            0.0, 0.0, false,
        ),
        Scenario::Motiontrack => (
            rand::gen_range(-5.5f32, 5.5f32),
            rand::gen_range(2.4f32, 5.2f32),
            -10.0,
            0.52,
            dir * 4.5,
            rand::gen_range(-1.5f32, 1.5f32),
            dir * 3.5, 0.0, false,
        ),
        Scenario::Spheretrack => (
            0.0, 3.6, -10.5, 0.54, dir * 5.2, 3.2, 2.8, 0.0, false,
        ),
        Scenario::Circletrack | Scenario::Circleshot => (
            0.0, 3.6, -11.0, 0.50, 0.0, 0.0, 0.0, 0.0, false,
        ),
        Scenario::Startrack => (
            rand::gen_range(-6.0f32, 6.0f32),
            rand::gen_range(2.0f32, 5.8f32),
            -11.0,
            0.52,
            dir * 6.8,
            dir * 4.8,
            0.0, 0.0, false,
        ),
        Scenario::Arctrack | Scenario::Ninjashot | Scenario::VtBerryTS | Scenario::Ghostshot => (
            rand::gen_range(-7.0f32, 7.0f32),
            rand::gen_range(2.2f32, 5.8f32),
            rand::gen_range(-12.5f32, -8.5f32),
            0.50,
            dir * 5.8,
            rand::gen_range(5.5f32, 9.5f32),
            0.0, 0.0, false,
        ),
        Scenario::Strafetrack | Scenario::Reactivetrack => (
            rand::gen_range(-5.0f32, 5.0f32),
            3.2,
            -7.5,
            0.50,
            dir * if cfg.scenario == Scenario::Reactivetrack { 9.8 } else { 8.2 },
            0.0, 0.0, 0.0, false,
        ),
        Scenario::Freetrack => (
            rand::gen_range(-6.0f32, 6.0f32),
            rand::gen_range(2.0f32, 5.8f32),
            rand::gen_range(-12.5f32, -8.5f32),
            0.56,
            dir * 5.8,
            rand::gen_range(-1.8f32, 1.8f32),
            0.0, 0.0, false,
        ),
        Scenario::Switchtrack | Scenario::AimlabsSwitching | Scenario::VtDotTS | Scenario::VtAdjustshot | Scenario::VtMiniphase => (
            rand::gen_range(-8.0f32, 8.0f32),
            rand::gen_range(1.8f32, 5.8f32),
            if cfg.scenario == Scenario::VtAdjustshot { rand::gen_range(-13.0f32, -7.0f32) } else { -10.5 },
            if cfg.scenario == Scenario::VtDotTS { 0.40 } else if cfg.scenario == Scenario::AimlabsSwitching { 0.64 } else { 0.54 },
            dir * if cfg.scenario == Scenario::VtMiniphase { 7.4 } else { 5.2 },
            rand::gen_range(-1.4f32, 1.4f32),
            0.0, 0.0, false,
        ),
    };

    Target {
        pos: vec3(x, y, z),
        vel: vec3(vx * spd_m, vy * spd_m, vz * spd_m),
        radius: (base_r * rad_m).clamp(0.18, 1.15),
        hp: max_hp,
        max_hp,
        strafe_timer: rand::gen_range(0.25f32, 0.75f32) / spd_m,
        ttl,
        phase: rand::gen_range(0.0f32, std::f32::consts::TAU),
        is_decoy,
    }
}

fn spawn_gridshot_unique(cfg: &Config, existing: &[Target], _skip_idx: Option<usize>) -> Target {
    let cols = [-2.4f32, 0.0, 2.4];
    let rows = [2.0f32, 3.8, 5.6];
    let mut free = Vec::new();
    for &c in &cols {
        for &r in &rows {
            // Exclude ALL currently occupied cells, including the one just shot,
            // so the target always jumps cleanly to a different cell in the 3x3 grid.
            let occupied = existing.iter().any(|t| {
                (t.pos.x - c).abs() < 0.2 && (t.pos.y - r).abs() < 0.2
            });
            if !occupied {
                free.push((c, r));
            }
        }
    }
    let (c, r) = if free.is_empty() {
        (0.0, 3.8)
    } else {
        free[rand::gen_range(0, free.len())]
    };
    let rad_m = cfg.difficulty.size_mult();
    let base_r = if cfg.scenario == Scenario::MicroGridshot { 0.36 } else { 0.80 };
    Target {
        pos: vec3(c, r, -11.5),
        vel: Vec3::ZERO,
        radius: (base_r * rad_m).clamp(0.22, 1.15),
        hp: 1.0,
        max_hp: 1.0,
        strafe_timer: 1.0,
        ttl: 0.0,
        phase: 0.0,
        is_decoy: false,
    }
}

fn reset_targets(cfg: &Config) -> Vec<Target> {
    if matches!(cfg.scenario, Scenario::Gridshot | Scenario::MicroGridshot) {
        let mut v = Vec::new();
        for _ in 0..3 {
            let t = spawn_gridshot_unique(cfg, &v, None);
            v.push(t);
        }
        return v;
    }
    if matches!(cfg.scenario, Scenario::Pianoshot | Scenario::Multilinetrace) {
        let rad = if cfg.scenario == Scenario::Pianoshot { 0.44 } else { 0.38 } * cfg.difficulty.size_mult();
        let n = if cfg.scenario == Scenario::Pianoshot { 5 } else { 4 };
        return (0..n)
            .map(|i| {
                let x = -5.5 + (i as f32) * (11.0 / (n - 1) as f32);
                let y = if cfg.scenario == Scenario::Pianoshot { 3.2 } else { 2.2 + (i % 2) as f32 * 2.4 };
                Target {
                    pos: vec3(x, y, -11.5),
                    vel: Vec3::ZERO,
                    radius: rad.clamp(0.20, 1.15),
                    hp: 1.0,
                    max_hp: 1.0,
                    strafe_timer: 1.0,
                    ttl: 0.0,
                    phase: 0.0,
                    is_decoy: false,
                }
            })
            .collect();
    }
    let count = match cfg.scenario {
        Scenario::Sixshot => 6,
        Scenario::Pentakill | Scenario::VtDotTS => 5,
        Scenario::Switchtrack
        | Scenario::VtBerryTS
        | Scenario::VtAdjustshot
        | Scenario::Scattershot
        | Scenario::Decisionshot => 4,
        Scenario::Headshot
        | Scenario::Supershot
        | Scenario::Ghostshot
        | Scenario::Circleshot
        | Scenario::AimlabsSwitching
        | Scenario::VtMiniphase => 3,
        Scenario::Twoshot | Scenario::Doubleshot | Scenario::Microshot => 2,
        _ => 1,
    };
    let mut list: Vec<Target> = (0..count).map(|_| spawn_target(cfg)).collect();
    if cfg.scenario == Scenario::Decisionshot && list.iter().all(|t| t.is_decoy) {
        list[0].is_decoy = false;
    }
    for (i, t) in list.iter_mut().enumerate() {
        t.phase = (i as f32) * (std::f32::consts::TAU / count.max(1) as f32);
    }
    list
}

fn ray_sphere_hit(origin: Vec3, dir: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    let oc = origin - center;
    let b = oc.dot(dir);
    let c = oc.dot(oc) - radius * radius;
    let disc = b * b - c;
    if disc < 0.0 {
        return None;
    }
    let t = -b - disc.sqrt();
    if t > 0.0 { Some(t) } else { None }
}

fn ui_button(x: f32, y: f32, w: f32, h: f32, label: &str, active: bool, accent: bool) -> bool {
    let (mx, my) = mouse_position();
    let hovered = mx >= x && mx <= x + w && my >= y && my <= y + h;
    let bg = if accent {
        if hovered { Color::from_rgba(46, 160, 67, 255) } else { Color::from_rgba(35, 134, 54, 255) }
    } else if active {
        Color::from_rgba(31, 46, 68, 255)
    } else if hovered {
        Color::from_rgba(38, 44, 54, 255)
    } else {
        Color::from_rgba(24, 28, 36, 255)
    };
    let border = if active {
        Color::from_rgba(88, 166, 255, 255)
    } else if hovered {
        Color::from_rgba(110, 118, 129, 255)
    } else {
        Color::from_rgba(48, 54, 61, 255)
    };

    draw_rectangle(x, y, w, h, bg);
    draw_rectangle_lines(x, y, w, h, 1.5, border);
    ui_text(label, x + 10.0, y + h * 0.65, 17.0, WHITE);

    hovered && is_mouse_button_pressed(MouseButton::Left)
}

fn ui_slider(x: f32, y: f32, w: f32, h: f32, val: f32, min_v: f32, max_v: f32) -> f32 {
    let norm = ((val - min_v) / (max_v - min_v)).clamp(0.0, 1.0);
    draw_rectangle(x, y + h * 0.35, w, h * 0.3, Color::from_rgba(48, 54, 61, 255));
    draw_rectangle(x, y + h * 0.35, w * norm, h * 0.3, Color::from_rgba(88, 166, 255, 255));
    let knob_x = x + w * norm;
    draw_circle(knob_x, y + h * 0.5, 8.0, WHITE);

    let (mx, my) = mouse_position();
    if is_mouse_button_down(MouseButton::Left)
        && mx >= x - 8.0
        && mx <= x + w + 8.0
        && my >= y
        && my <= y + h
    {
        let new_norm = ((mx - x) / w).clamp(0.0, 1.0);
        return min_v + new_norm * (max_v - min_v);
    }
    val
}

fn draw_arena(
    targets: &[Target],
    target_color: Color,
    hit_idx: Option<usize>,
    is_continuous: bool,
    quality: GraphicsQuality,
    arena_bg: ArenaBg,
    galaxy_tex: &Texture2D,
    custom_bg_tex: Option<&Texture2D>,
) {
    let (floor_col, wall_col, grid_col) = match arena_bg {
        ArenaBg::GreyGrid => (
            Color::from_rgba(46, 50, 58, 255),
            Color::from_rgba(58, 63, 72, 255),
            Color::from_rgba(88, 94, 108, 255),
        ),
        ArenaBg::PinkGalaxy => (
            Color::from_rgba(26, 20, 36, 255),
            Color::from_rgba(255, 255, 255, 235),
            Color::from_rgba(120, 75, 140, 140),
        ),
        ArenaBg::DarkNight => (
            Color::from_rgba(16, 19, 25, 255),
            Color::from_rgba(22, 26, 34, 255),
            Color::from_rgba(42, 48, 60, 255),
        ),
        ArenaBg::CustomImage => (
            Color::from_rgba(36, 40, 48, 255),
            Color::from_rgba(255, 255, 255, 235),
            Color::from_rgba(90, 96, 110, 140),
        ),
    };

    // Full symmetric 360-degree room so front, back, left, right, floor & ceiling match identically
    let room_tex = match arena_bg {
        ArenaBg::PinkGalaxy => Some(galaxy_tex),
        ArenaBg::CustomImage => custom_bg_tex.or(Some(galaxy_tex)),
        _ => None,
    };
    let surf_col = if room_tex.is_some() { WHITE } else { floor_col };
    let wall_surf_col = if room_tex.is_some() { WHITE } else { wall_col };

    // Floor & Ceiling (centered at x=0, z=0, covering -13.5..+13.5)
    draw_plane(vec3(0.0, 0.0, 0.0), vec2(27.0, 27.0), room_tex, surf_col);
    draw_plane(vec3(0.0, 11.0, 0.0), vec2(27.0, 27.0), room_tex, surf_col);

    // Front wall (-Z) & Back wall (+Z)
    draw_cube(vec3(0.0, 5.5, -13.5), vec3(27.0, 11.0, 0.4), room_tex, wall_surf_col);
    draw_cube(vec3(0.0, 5.5, 13.5), vec3(27.0, 11.0, 0.4), room_tex, wall_surf_col);

    // Left wall (-X) & Right wall (+X) — full depth so there are no gaps anywhere
    draw_cube(vec3(-13.5, 5.5, 0.0), vec3(0.4, 11.0, 27.0), room_tex, wall_surf_col);
    draw_cube(vec3(13.5, 5.5, 0.0), vec3(0.4, 11.0, 27.0), room_tex, wall_surf_col);

    // Full 3D Room Grid ("cuadritos" symmetrically on floor, ceiling, and all 4 walls)
    if quality != GraphicsQuality::Low || arena_bg == ArenaBg::GreyGrid {
        let step = if quality == GraphicsQuality::Low { 2 } else { 1 };
        draw_grid(26, step as f32, grid_col, grid_col);

        let mut x = -13;
        while x <= 13 {
            // Front (-Z) & Back (+Z) vertical lines
            draw_line_3d(vec3(x as f32, 0.0, -13.28), vec3(x as f32, 11.0, -13.28), grid_col);
            draw_line_3d(vec3(x as f32, 0.0, 13.28), vec3(x as f32, 11.0, 13.28), grid_col);
            // Ceiling lines along Z
            draw_line_3d(vec3(x as f32, 10.98, -13.3), vec3(x as f32, 10.98, 13.3), grid_col);
            x += step;
        }
        let mut z = -13;
        while z <= 13 {
            // Left (-X) & Right (+X) vertical lines
            draw_line_3d(vec3(-13.28, 0.0, z as f32), vec3(-13.28, 11.0, z as f32), grid_col);
            draw_line_3d(vec3(13.28, 0.0, z as f32), vec3(13.28, 11.0, z as f32), grid_col);
            // Ceiling lines along X
            draw_line_3d(vec3(-13.3, 10.98, z as f32), vec3(13.3, 10.98, z as f32), grid_col);
            z += step;
        }
        let mut y = 0;
        while y <= 11 {
            // Horizontal rings around all 4 walls
            draw_line_3d(vec3(-13.3, y as f32, -13.28), vec3(13.3, y as f32, -13.28), grid_col);
            draw_line_3d(vec3(-13.3, y as f32, 13.28), vec3(13.3, y as f32, 13.28), grid_col);
            draw_line_3d(vec3(-13.28, y as f32, -13.3), vec3(-13.28, y as f32, 13.3), grid_col);
            draw_line_3d(vec3(13.28, y as f32, -13.3), vec3(13.28, y as f32, 13.3), grid_col);
            y += step;
        }
    }

    for (i, t) in targets.iter().enumerate() {
        let is_aimed = hit_idx == Some(i) && is_continuous;
        let hp_ratio = (t.hp / t.max_hp).clamp(0.0, 1.0);
        let color = if t.is_decoy {
            Color::from_rgba(160, 45, 55, 255)
        } else if is_aimed {
            Color::from_rgba(86, 211, 100, 255)
        } else if t.max_hp > 1.0 && hp_ratio < 0.99 {
            Color::new(1.0, hp_ratio * 0.65, 0.25, 1.0)
        } else {
            target_color
        };

        draw_sphere(t.pos, t.radius, None, color);
        if quality == GraphicsQuality::High {
            draw_sphere_wires(t.pos, t.radius * 1.015, None, Color::from_rgba(255, 255, 255, 95));
        } else if quality == GraphicsQuality::Medium {
            draw_sphere_wires(t.pos, t.radius * 1.01, None, Color::from_rgba(255, 255, 255, 45));
        }
    }
}

fn draw_limb(a: Vec3, b: Vec3, radius: f32, color: Color) {
    let steps = 5;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        draw_sphere(a.lerp(b, t), radius, None, color);
    }
}

fn draw_third_person_avatar(player_pos: Vec3, yaw: f32, walk_phase: f32, is_moving: bool) {
    let right = vec3(-yaw.sin(), 0.0, yaw.cos());
    let fwd = vec3(yaw.cos(), 0.0, yaw.sin());

    let suit = Color::from_rgba(48, 58, 76, 255);
    let armor = Color::from_rgba(255, 110, 195, 255); // Zenit pink accent
    let dark_cloth = Color::from_rgba(28, 32, 42, 255);
    let skin = Color::from_rgba(220, 182, 152, 255);
    let visor = Color::from_rgba(88, 166, 255, 255);

    let swing = if is_moving { walk_phase.sin() * 0.28 } else { 0.0 };

    // Legs (articulated thighs + calves + boots)
    let hip_l = player_pos - right * 0.14 + vec3(0.0, -1.05, 0.0);
    let hip_r = player_pos + right * 0.14 + vec3(0.0, -1.05, 0.0);
    let foot_l = hip_l + fwd * swing + vec3(0.0, -0.95, 0.0);
    let foot_r = hip_r - fwd * swing + vec3(0.0, -0.95, 0.0);
    draw_limb(hip_l, foot_l, 0.11, dark_cloth);
    draw_limb(hip_r, foot_r, 0.11, dark_cloth);
    draw_sphere(foot_l + fwd * 0.06, 0.11, None, Color::from_rgba(20, 22, 28, 255));
    draw_sphere(foot_r + fwd * 0.06, 0.11, None, Color::from_rgba(20, 22, 28, 255));

    // Pelvis & Torso (rounded humanoid chest + shoulder pads)
    draw_sphere(player_pos + vec3(0.0, -1.00, 0.0), 0.23, None, dark_cloth);
    draw_cylinder(player_pos + vec3(0.0, -1.00, 0.0), 0.27, 0.24, 0.68, None, suit);
    draw_sphere(player_pos + vec3(0.0, -0.40, 0.0), 0.26, None, suit);
    // Chest armor accent
    draw_sphere(player_pos + fwd * 0.08 + vec3(0.0, -0.52, 0.0), 0.22, None, armor);

    // Neck & Head + Tactical Visor
    draw_cylinder(player_pos + vec3(0.0, -0.25, 0.0), 0.09, 0.10, 0.18, None, skin);
    let head_pos = player_pos + vec3(0.0, -0.02, 0.0);
    draw_sphere(head_pos, 0.20, None, skin);
    draw_sphere(head_pos + vec3(0.0, 0.05, 0.0) - fwd * 0.03, 0.205, None, dark_cloth); // Helmet/hair
    draw_sphere(head_pos + fwd * 0.14 + vec3(0.0, 0.02, 0.0), 0.10, None, visor);

    // Shoulders & Arms
    let sh_l = player_pos - right * 0.30 + vec3(0.0, -0.38, 0.0);
    let sh_r = player_pos + right * 0.30 + vec3(0.0, -0.38, 0.0);
    draw_sphere(sh_l, 0.11, None, armor);
    draw_sphere(sh_r, 0.11, None, armor);

    // Aiming right arm & support left arm holding weapon
    let hand_r = player_pos + right * 0.26 + fwd * 0.42 + vec3(0.0, -0.46, 0.0);
    let hand_l = player_pos + right * 0.14 + fwd * 0.54 + vec3(0.0, -0.48, 0.0);
    draw_limb(sh_r, hand_r, 0.085, suit);
    draw_limb(sh_l, hand_l, 0.085, suit);
    draw_sphere(hand_r, 0.07, None, skin);
    draw_sphere(hand_l, 0.07, None, skin);

    // Sleek rifle barrel
    let gun_start = hand_r - fwd * 0.15;
    let gun_end = hand_l + fwd * 0.45;
    draw_limb(gun_start, gun_end, 0.045, Color::from_rgba(25, 28, 36, 255));
}

fn draw_crosshair_at(cx: f32, cy: f32, style: CrosshairStyle, color: Color) {
    if matches!(style, CrosshairStyle::Cross | CrosshairStyle::CrossDot) {
        let gap = 3.0;
        let len = 8.0;
        draw_line(cx - gap - len, cy, cx - gap, cy, 2.0, color);
        draw_line(cx + gap, cy, cx + gap + len, cy, 2.0, color);
        draw_line(cx, cy - gap - len, cx, cy - gap, 2.0, color);
        draw_line(cx, cy + gap, cx, cy + gap + len, 2.0, color);
    }
    if matches!(style, CrosshairStyle::Dot | CrosshairStyle::CrossDot) {
        draw_circle(cx, cy, 2.2, color);
    }
}

fn draw_crosshair(sw: f32, sh: f32, style: CrosshairStyle, color: Color) {
    draw_crosshair_at(sw * 0.5, sh * 0.5, style, color);
}

fn draw_scenario_preview(x: f32, y: f32, w: f32, h: f32, scenario: Scenario, target_color: Color, t: f32) {
    draw_rectangle(x, y, w, h, Color::from_rgba(14, 17, 24, 255));
    draw_rectangle_lines(x, y, w, h, 1.0, Color::from_rgba(48, 54, 61, 255));
    draw_line(x + 6.0, y + h * 0.80, x + w - 6.0, y + h * 0.80, 1.0, Color::from_rgba(48, 64, 88, 255));

    let cx = x + w * 0.5;
    let cy = y + h * 0.46;

    match scenario {
        Scenario::Gridshot | Scenario::MicroGridshot => {
            let step_x = 34.0;
            let step_y = 30.0;
            let r = if scenario == Scenario::MicroGridshot { 6.0 } else { 12.0 };
            let phase = (t * 2.2) as usize;
            for row in 0..3 {
                for col in 0..3 {
                    let gx = cx + (col as f32 - 1.0) * step_x;
                    let gy = cy + (row as f32 - 1.0) * step_y;
                    let idx = row * 3 + col;
                    draw_circle_lines(gx, gy, r, 1.0, Color::from_rgba(55, 62, 78, 120));
                    if idx == phase % 9 || idx == (phase + 3) % 9 || idx == (phase + 6) % 9 {
                        draw_circle(gx, gy, r, target_color);
                    }
                }
            }
        }
        Scenario::Spidershot => {
            draw_circle(cx, cy, 9.0, Color::from_rgba(255, 255, 255, 90));
            let step = (t * 2.0) as usize % 4;
            let offsets = [(-68.0, -36.0), (68.0, 32.0), (-64.0, 34.0), (66.0, -34.0)];
            let (ox, oy) = offsets[step];
            let show_edge = ((t * 4.0) as usize) % 2 == 1;
            if show_edge {
                draw_line(cx, cy, cx + ox, cy + oy, 1.5, Color::from_rgba(88, 166, 255, 160));
                draw_circle(cx + ox, cy + oy, 10.0, target_color);
            } else {
                draw_circle(cx, cy, 10.0, target_color);
            }
        }
        Scenario::Headshot | Scenario::Pianoshot | Scenario::Multilinetrace => {
            let n = if scenario == Scenario::Pianoshot { 5 } else { 4 };
            let active = (t * 3.0) as usize % n;
            for i in 0..n {
                let px = x + 30.0 + (i as f32) * ((w - 60.0) / (n - 1) as f32);
                let py = if scenario == Scenario::Multilinetrace {
                    cy + if i % 2 == 0 { -22.0 } else { 22.0 }
                } else {
                    cy
                };
                if i < n - 1 && scenario == Scenario::Multilinetrace {
                    let nx = x + 30.0 + ((i + 1) as f32) * ((w - 60.0) / (n - 1) as f32);
                    let ny = cy + if (i + 1) % 2 == 0 { -22.0 } else { 22.0 };
                    draw_line(px, py, nx, ny, 1.5, Color::from_rgba(88, 166, 255, 140));
                }
                let col = if i == active { Color::from_rgba(86, 211, 100, 255) } else { target_color };
                draw_circle(px, py, if scenario == Scenario::Headshot { 7.0 } else { 9.5 }, col);
            }
        }
        Scenario::Decisionshot => {
            let pts = [(-56.0, -24.0, false), (0.0, 20.0, true), (56.0, -18.0, false), (-30.0, 32.0, true)];
            for (ox, oy, decoy) in pts {
                let px = cx + ox + (t * 1.5).sin() * 6.0;
                let py = cy + oy;
                if decoy {
                    draw_circle(px, py, 10.0, Color::from_rgba(160, 45, 55, 255));
                    draw_line(px - 6.0, py - 6.0, px + 6.0, py + 6.0, 2.0, WHITE);
                    draw_line(px + 6.0, py - 6.0, px - 6.0, py + 6.0, 2.0, WHITE);
                } else {
                    draw_circle(px, py, 10.0, target_color);
                }
            }
        }
        Scenario::Reflexshot | Scenario::Speedshot | Scenario::Detection => {
            let prog = (t * 1.3) % 1.0;
            let px = cx + ((t * 1.3).floor() * 2.1).sin() * (w * 0.30);
            let py = cy + ((t * 1.3).floor() * 3.7).cos() * 28.0;
            draw_circle(px, py, 10.5 * (1.0 - prog * 0.25), target_color);
            draw_rectangle(x + 24.0, y + h - 22.0, w - 48.0, 5.0, Color::from_rgba(32, 36, 44, 255));
            draw_rectangle(x + 24.0, y + h - 22.0, (w - 48.0) * (1.0 - prog), 5.0, Color::from_rgba(255, 110, 195, 255));
        }
        Scenario::Circletrack | Scenario::Circleshot => {
            draw_circle_lines(cx, cy, 42.0, 1.0, Color::from_rgba(60, 72, 92, 140));
            let n = if scenario == Scenario::Circleshot { 3 } else { 1 };
            for i in 0..n {
                let ang = t * 2.6 + (i as f32) * (std::f32::consts::TAU / n as f32);
                let px = cx + ang.cos() * 42.0;
                let py = cy + ang.sin() * 34.0;
                draw_circle(px, py, 10.0, target_color);
            }
        }
        Scenario::Spheretrack | Scenario::Motiontrack => {
            let depth = (t * 2.2).sin();
            let px = cx + (t * 1.7).cos() * (w * 0.28);
            let py = cy + (t * 1.3).sin() * 20.0;
            let r = 10.0 + depth * 4.5;
            draw_circle(px, py, r, target_color);
            draw_circle_lines(px, py, r + 4.0, 1.2, Color::from_rgba(86, 211, 100, 160));
        }
        Scenario::Startrack => {
            let px = cx + (t * 2.4).sin() * (w * 0.34);
            let py = cy + (t * 4.8).sin() * 32.0;
            draw_circle(px, py, 10.0, target_color);
        }
        _ if scenario.is_switching() => {
            for i in 0..3 {
                let px = x + w * (0.25 + i as f32 * 0.25) + (t * 1.8 + i as f32 * 2.0).sin() * 14.0;
                let py = cy + (t * 2.3 + i as f32).cos() * 16.0;
                draw_circle(px, py, 9.5, target_color);
                let hp = if i == 1 { 0.45 } else { 1.0 };
                draw_rectangle(px - 14.0, py - 17.0, 28.0, 4.0, Color::from_rgba(30, 34, 42, 255));
                draw_rectangle(px - 14.0, py - 17.0, 28.0 * hp, 4.0, Color::from_rgba(63, 185, 80, 255));
            }
        }
        _ if scenario.has_gravity() => {
            for i in 0..3 {
                let phase = (t * 1.4 + i as f32 * 0.9) % 1.0;
                let arc = 4.0 * phase * (1.0 - phase);
                let px = x + 36.0 + ((t * 45.0 + i as f32 * 70.0) % (w - 72.0));
                let py = y + h * 0.74 - arc * (h * 0.52);
                draw_circle(px, py, 9.0, target_color);
            }
        }
        _ if scenario.is_tracking() || matches!(scenario, Scenario::Strafeshot | Scenario::Motionshot) => {
            let spd = if matches!(scenario, Scenario::Strafetrack | Scenario::Reactivetrack | Scenario::Strafeshot) { 3.8 } else { 2.2 };
            let px = cx + (t * spd).sin() * (w * 0.34);
            let py = cy + (t * 1.5).cos() * 14.0;
            draw_circle(px, py, 10.5, target_color);
            draw_circle_lines(px, py, 14.5, 1.5, Color::from_rgba(86, 211, 100, 180));
        }
        _ => {
            let pts = [(0.24, 0.32), (0.52, 0.54), (0.76, 0.30), (0.36, 0.64), (0.68, 0.56), (0.45, 0.28)];
            let n = if matches!(scenario, Scenario::Twoshot | Scenario::Microshot | Scenario::Doubleshot) { 2 } else { 5 };
            for i in 0..n {
                let (rx, ry) = pts[i];
                let pulse = 1.0 + 0.08 * (t * 4.0 + i as f32).sin();
                draw_circle(x + w * rx, y + h * ry, 8.0 * pulse, target_color);
            }
        }
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    rand::srand(miniquad::date::now() as u64);

    let font_loaded = load_ttf_font_from_bytes(include_bytes!("C:\\Windows\\Fonts\\comicbd.ttf")).ok();
    let _ = UI_FONT.set(font_loaded);

    let mut cfg = Config::default();
    apply_profile(&mut cfg, GameProfile::Cs2);
    cfg.load();
    set_fullscreen(cfg.fullscreen);
    let mut show_settings = false;

    let logo_tex = Texture2D::from_file_with_format(
        include_bytes!("../assets/logo.png"),
        Some(ImageFormat::Png),
    );
    logo_tex.set_filter(FilterMode::Linear);

    let galaxy_tex = Texture2D::from_file_with_format(
        include_bytes!("../assets/galaxy_bg.png"),
        Some(ImageFormat::Png),
    );
    galaxy_tex.set_filter(FilterMode::Linear);

    let load_custom_tex = |path: &str| -> Option<Texture2D> {
        let bytes = std::fs::read(path).ok()?;
        let lower = path.to_lowercase();
        let fmt = if lower.ends_with(".png") {
            Some(ImageFormat::Png)
        } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
            Some(ImageFormat::Jpeg)
        } else if lower.ends_with(".bmp") {
            Some(ImageFormat::Bmp)
        } else {
            None
        };
        let tex = Texture2D::from_file_with_format(&bytes, fmt);
        tex.set_filter(FilterMode::Linear);
        Some(tex)
    };

    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let mut custom_bg_tex: Option<Texture2D> = {
        let mut found = None;
        if !cfg.custom_bg_path.is_empty() {
            found = load_custom_tex(&cfg.custom_bg_path);
        }
        if found.is_none() {
            for name in ["fondo.png", "fondo.jpg", "fondo.jpeg", "fondo.bmp"] {
                let p1 = std::path::PathBuf::from(name);
                if let Some(t) = load_custom_tex(&p1.to_string_lossy()) {
                    found = Some(t);
                    break;
                }
                if let Some(ref d) = exe_dir {
                    let p2 = d.join(name);
                    if let Some(t) = load_custom_tex(&p2.to_string_lossy()) {
                        found = Some(t);
                        break;
                    }
                }
            }
        }
        found
    };
    let (img_pick_tx, img_pick_rx) = mpsc::channel::<String>();

    let hit_bytes: [&'static [u8]; 4] = [
        include_bytes!("../assets/hit1.wav"),
        include_bytes!("../assets/hit2.wav"),
        include_bytes!("../assets/hit3.wav"),
        include_bytes!("../assets/hit4.wav"),
    ];

    let (audio_tx, audio_rx) = mpsc::channel::<AudioCmd>();
    let init_music_vol = cfg.music_volume;
    std::thread::spawn(move || {
        let jazz_bytes: [&'static [u8]; 4] = [
            include_bytes!("../assets/jazz1.wav"),
            include_bytes!("../assets/jazz2.wav"),
            include_bytes!("../assets/jazz3.wav"),
            include_bytes!("../assets/jazz4.wav"),
        ];
        let hit_samples: [Vec<f32>; 4] = [
            Decoder::new(Cursor::new(hit_bytes[0]))
                .map(|d| d.convert_samples::<f32>().collect())
                .unwrap_or_default(),
            Decoder::new(Cursor::new(hit_bytes[1]))
                .map(|d| d.convert_samples::<f32>().collect())
                .unwrap_or_default(),
            Decoder::new(Cursor::new(hit_bytes[2]))
                .map(|d| d.convert_samples::<f32>().collect())
                .unwrap_or_default(),
            Decoder::new(Cursor::new(hit_bytes[3]))
                .map(|d| d.convert_samples::<f32>().collect())
                .unwrap_or_default(),
        ];

        let stream_pair = OutputStream::try_default().ok();
        let music_sink = stream_pair
            .as_ref()
            .and_then(|(_, handle)| Sink::try_new(handle).ok());

        let mut track_idx: usize = 0;
        if let Some(ref sink) = music_sink {
            sink.set_volume(init_music_vol);
            if let Ok(dec) = Decoder::new(Cursor::new(jazz_bytes[0])) {
                sink.append(dec);
            }
        }

        loop {
            while let Ok(cmd) = audio_rx.try_recv() {
                match cmd {
                    AudioCmd::PlayHit(idx, vol) => {
                        let i = idx.min(3);
                        if let Some((_, ref handle)) = stream_pair {
                            if !hit_samples[i].is_empty() {
                                let src = SamplesBuffer::new(2, 44100, hit_samples[i].clone()).amplify(vol);
                                if handle.play_raw(src).is_err() {
                                    play_wav_winmm(hit_bytes[i]);
                                }
                            } else {
                                play_wav_winmm(hit_bytes[i]);
                            }
                        } else {
                            play_wav_winmm(hit_bytes[i]);
                        }
                    }
                    AudioCmd::SetMusicVol(v) => {
                        if let Some(ref sink) = music_sink {
                            sink.set_volume(v);
                        }
                    }
                }
            }

            if let Some(ref sink) = music_sink {
                if sink.empty() {
                    track_idx = (track_idx + 1) % jazz_bytes.len();
                    if let Ok(dec) = Decoder::new(Cursor::new(jazz_bytes[track_idx])) {
                        sink.append(dec);
                    }
                }
            }

            std::thread::sleep(std::time::Duration::from_millis(8));
        }
    });

    let mut last_music_vol: f32 = cfg.music_volume;
    let mut hit_sound_cooldown: f32 = 0.0;

    // Non-blocking Discord Rich Presence worker (reads discord_app_id.txt if present)
    let (drp_tx, drp_rx) = mpsc::channel::<(String, String)>();
    std::thread::spawn(move || {
        let app_id = std::fs::read_to_string("discord_app_id.txt")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()));
        if let Some(id) = app_id {
            if let Ok(mut client) = DiscordIpcClient::new(&id) {
                if client.connect().is_ok() {
                    while let Ok((details, state_txt)) = drp_rx.recv() {
                        let payload = activity::Activity::new()
                            .details(&details)
                            .state(&state_txt)
                            .buttons(vec![activity::Button::new(
                                "GitHub (OwTin)",
                                "https://github.com/OwTin",
                            )]);
                        let _ = client.set_activity(payload);
                    }
                }
            }
        }
    });
    let mut last_drp_key = String::new();

    let mut state = AppState::Welcome;
    let mut targets = reset_targets(&cfg);

    let mut player_pos = vec3(0.0, 3.2, 2.0);
    let mut player_vy: f32 = 0.0;
    let mut walk_phase: f32 = 0.0;
    let mut is_moving = false;
    let mut yaw: f32 = -std::f32::consts::FRAC_PI_2;
    let mut pitch: f32 = 0.0;
    let mut preview_time: f32 = 0.0;

    let mut time_left = cfg.duration_sec;
    let mut score: i32 = 0;
    let mut hits: u32 = 0;
    let mut shots: u32 = 0;
    let mut track_ticks: u32 = 0;
    let mut track_hits: u32 = 0;

    loop {
        let frame_start = std::time::Instant::now();
        let dt = get_frame_time().min(0.05);
        preview_time += dt;
        clear_background(Color::from_rgba(16, 20, 26, 255));

        if (cfg.music_volume - last_music_vol).abs() > 0.005 {
            last_music_vol = cfg.music_volume;
            let _ = audio_tx.send(AudioCmd::SetMusicVol(cfg.music_volume));
        }

        // Handle image chosen from the Windows file picker dialog
        while let Ok(picked_path) = img_pick_rx.try_recv() {
            if let Some(tex) = load_custom_tex(&picked_path) {
                custom_bg_tex = Some(tex);
                cfg.custom_bg_path = picked_path;
                cfg.arena_bg = ArenaBg::CustomImage;
                cfg.save();
            }
        }

        let drp_key = format!("{}|{}|{:?}", cfg.profile.name(), cfg.scenario.label(), state == AppState::Playing);
        if drp_key != last_drp_key {
            last_drp_key = drp_key;
            let details = if state == AppState::Playing {
                format!("Entrenando: {}", cfg.scenario.label())
            } else {
                "En el menu de Zenit Aim".to_string()
            };
            let state_txt = format!("Perfil: {} ({})", cfg.profile.name(), cfg.camera_view.label());
            let _ = drp_tx.send((details, state_txt));
        }

        if is_key_pressed(KeyCode::F11) {
            cfg.fullscreen = !cfg.fullscreen;
            set_fullscreen(cfg.fullscreen);
        }

        if is_key_pressed(KeyCode::R) && state != AppState::Menu && state != AppState::Welcome {
            targets = reset_targets(&cfg);
            time_left = cfg.duration_sec;
            score = 0;
            hits = 0;
            shots = 0;
            track_ticks = 0;
            track_hits = 0;
            yaw = -std::f32::consts::FRAC_PI_2;
            pitch = 0.0;
            player_pos = vec3(0.0, 3.2, 2.0);
            player_vy = 0.0;
            state = AppState::Playing;
            set_cursor_grab(true);
            show_mouse(false);
        }

        if state == AppState::Playing && is_key_pressed(KeyCode::Escape) {
            state = AppState::Menu;
            set_cursor_grab(false);
            show_mouse(true);
        }

        let forward = vec3(
            yaw.cos() * pitch.cos(),
            pitch.sin(),
            yaw.sin() * pitch.cos(),
        )
        .normalize();

        let right_vec = forward.cross(Vec3::Y).normalize();
        let cam_pos = if cfg.camera_view == CameraView::ThirdPerson {
            player_pos - forward * 2.6 + right_vec * 0.72 + vec3(0.0, 0.35, 0.0)
        } else {
            player_pos
        };

        let mut hit_idx: Option<usize> = None;

        if state == AppState::Playing {
            let delta = mouse_delta_position();
            let dx = -delta.x * screen_width() * 0.5;
            let dy = -delta.y * screen_height() * 0.5;

            let sens = cfg.rad_per_px();
            yaw += dx * sens;
            pitch = (pitch - dy * sens).clamp(-1.35, 1.35);

            // Dynamic movement in Third Person (WASD + Space jump)
            is_moving = false;
            if cfg.camera_view == CameraView::ThirdPerson {
                let flat_fwd = vec3(yaw.cos(), 0.0, yaw.sin()).normalize();
                let flat_right = vec3(-yaw.sin(), 0.0, yaw.cos()).normalize();
                let mut move_dir = Vec3::ZERO;
                if is_key_down(KeyCode::W) { move_dir += flat_fwd; }
                if is_key_down(KeyCode::S) { move_dir -= flat_fwd; }
                if is_key_down(KeyCode::D) { move_dir += flat_right; }
                if is_key_down(KeyCode::A) { move_dir -= flat_right; }
                if move_dir.length_squared() > 0.0 {
                    is_moving = true;
                    walk_phase += dt * 11.0;
                    player_pos += move_dir.normalize() * 7.5 * dt;
                    player_pos.x = player_pos.x.clamp(-11.2, 11.2);
                    player_pos.z = player_pos.z.clamp(-4.5, 5.5);
                }
                if is_key_pressed(KeyCode::Space) && player_pos.y <= 3.21 {
                    player_vy = 7.2;
                }
                player_vy -= 18.0 * dt;
                player_pos.y += player_vy * dt;
                if player_pos.y < 3.2 {
                    player_pos.y = 3.2;
                    player_vy = 0.0;
                }
            }

            time_left -= dt;
            if time_left <= 0.0 {
                time_left = 0.0;
                state = AppState::Finished;
                set_cursor_grab(false);
                show_mouse(true);
            }

            let spd_m = cfg.difficulty.speed_mult();

            // Update TTL for timed reflex/decision modes
            for i in 0..targets.len() {
                if targets[i].ttl > 0.0 {
                    targets[i].ttl -= dt;
                    if targets[i].ttl <= 0.0 {
                        targets[i] = spawn_target(&cfg);
                    }
                }
            }

            let moving = cfg.scenario.is_tracking()
                || cfg.scenario.is_switching()
                || cfg.scenario.has_gravity()
                || matches!(
                    cfg.scenario,
                    Scenario::Motionshot
                        | Scenario::Strafeshot
                        | Scenario::Circleshot
                        | Scenario::Pentakill
                        | Scenario::Freeplaytc
                        | Scenario::Supershot
                        | Scenario::Doubleshot
                );

            if moving {
                for (ti, t) in targets.iter_mut().enumerate() {
                    if matches!(cfg.scenario, Scenario::Circletrack | Scenario::Circleshot) {
                        t.phase += dt * 2.4 * spd_m;
                        let r_orb = if cfg.scenario == Scenario::Circleshot { 4.2 } else { 3.5 };
                        t.pos.x = t.phase.cos() * r_orb;
                        t.pos.y = 3.6 + t.phase.sin() * 2.0;
                        t.pos.z = -11.0 + (t.phase * 0.5).sin() * 1.4;
                        continue;
                    }

                    if matches!(
                        cfg.scenario,
                        Scenario::Strafetrack | Scenario::Reactivetrack | Scenario::Strafeshot | Scenario::VtMiniphase
                    ) {
                        t.strafe_timer -= dt;
                        if t.strafe_timer <= 0.0 {
                            t.strafe_timer = rand::gen_range(0.20f32, 0.60f32) / spd_m;
                            t.vel.x = -t.vel.x;
                            t.vel.y = rand::gen_range(-2.2f32, 2.2f32) * spd_m;
                        }
                    } else if cfg.scenario.has_gravity() {
                        t.vel.y -= 9.5 * spd_m * dt;
                    }

                    t.pos += t.vel * dt;

                    let x_bound = if cfg.scenario == Scenario::Microstartrack { 2.8 } else { 8.5 };
                    if t.pos.x < -x_bound || t.pos.x > x_bound {
                        t.vel.x = -t.vel.x;
                        t.pos.x = t.pos.x.clamp(-x_bound, x_bound);
                    }
                    if t.pos.z < -13.0 || t.pos.z > -6.5 {
                        t.vel.z = -t.vel.z;
                        t.pos.z = t.pos.z.clamp(-13.0, -6.5);
                    }

                    let floor_y = 1.1;
                    let ceil_y = 7.4;
                    if t.pos.y <= floor_y {
                        t.pos.y = floor_y;
                        if cfg.scenario.has_gravity() {
                            t.vel.y = rand::gen_range(6.0f32, 9.5f32) * spd_m;
                        } else {
                            t.vel.y = -t.vel.y;
                        }
                    } else if t.pos.y >= ceil_y {
                        t.pos.y = ceil_y;
                        t.vel.y = -t.vel.y.abs();
                    }
                    let _ = ti;
                }
            }

            let mut best_dist = f32::MAX;
            for (i, t) in targets.iter().enumerate() {
                if let Some(d) = ray_sphere_hit(cam_pos, forward, t.pos, t.radius) {
                    if d < best_dist {
                        best_dist = d;
                        hit_idx = Some(i);
                    }
                }
            }

            hit_sound_cooldown = (hit_sound_cooldown - dt).max(0.0);
            if is_mouse_button_pressed(MouseButton::Left) {
                hit_sound_cooldown = 0.0;
            }

            if cfg.scenario.is_tracking() || cfg.scenario.is_switching() {
                if is_mouse_button_down(MouseButton::Left) {
                    track_ticks += 1;
                    if let Some(idx) = hit_idx {
                        track_hits += 1;
                        score += 10;
                        if cfg.hit_sound_enabled && hit_sound_cooldown <= 0.0 {
                            let _ = audio_tx.send(AudioCmd::PlayHit(cfg.hit_sound_idx, 0.90));
                            hit_sound_cooldown = 0.085;
                        }
                        if cfg.scenario.is_switching() {
                            targets[idx].hp -= 100.0 * dt;
                            if targets[idx].hp <= 0.0 {
                                hits += 1;
                                score += 100;
                                if cfg.hit_sound_enabled {
                                    let _ = audio_tx.send(AudioCmd::PlayHit(cfg.hit_sound_idx, 1.0));
                                }
                                if matches!(cfg.scenario, Scenario::Gridshot | Scenario::MicroGridshot) {
                                    targets[idx] = spawn_gridshot_unique(&cfg, &targets, Some(idx));
                                } else {
                                    targets[idx] = spawn_target(&cfg);
                                }
                            }
                        }
                    }
                }
            } else if is_mouse_button_pressed(MouseButton::Left) {
                shots += 1;
                if let Some(idx) = hit_idx {
                    if targets[idx].is_decoy {
                        score = (score - 80).max(0);
                    } else {
                        hits += 1;
                        score += 100;
                        if cfg.hit_sound_enabled {
                            let _ = audio_tx.send(AudioCmd::PlayHit(cfg.hit_sound_idx, 1.0));
                        }
                    }
                    if matches!(cfg.scenario, Scenario::Gridshot | Scenario::MicroGridshot) {
                        targets[idx] = spawn_gridshot_unique(&cfg, &targets, Some(idx));
                    } else if cfg.scenario == Scenario::Spidershot {
                        let mut nt = spawn_target(&cfg);
                        if hits % 2 == 1 {
                            let sx = if rand::gen_range(0, 2) == 0 { -1.0 } else { 1.0 };
                            nt.pos = vec3(sx * rand::gen_range(5.5f32, 9.0f32), rand::gen_range(1.6f32, 5.8f32), -11.5);
                        }
                        targets[idx] = nt;
                    } else {
                        targets[idx] = spawn_target(&cfg);
                    }
                } else if cfg.scenario != Scenario::Freeplaytc {
                    score = (score - 25).max(0);
                }
            }
        }

        let cam3d = Camera3D {
            position: cam_pos,
            target: cam_pos + forward,
            up: Vec3::Y,
            fovy: cfg.fov_deg.to_radians(),
            ..Default::default()
        };
        set_camera(&cam3d);

        let target_palette = [
            ("Perfil", Color::from_rgba(248, 81, 73, 255)),
            ("Rojo", Color::from_rgba(248, 81, 73, 255)),
            ("Cian", Color::from_rgba(0, 210, 255, 255)),
            ("Verde", Color::from_rgba(63, 185, 80, 255)),
            ("Amarillo", Color::from_rgba(235, 190, 40, 255)),
            ("Morado", Color::from_rgba(188, 120, 255, 255)),
        ];

        let t_color = if cfg.target_color_idx == 0 {
            match cfg.profile {
                GameProfile::Cs2 | GameProfile::Valorant | GameProfile::ApexLegends => Color::from_rgba(248, 81, 73, 255),
                GameProfile::TheFinals | GameProfile::Warzone => Color::from_rgba(210, 153, 34, 255),
                GameProfile::ArcRaiders | GameProfile::Fortnite => Color::from_rgba(88, 166, 255, 255),
                GameProfile::RobRoom | GameProfile::MarvelRivals => Color::from_rgba(63, 185, 80, 255),
                GameProfile::Custom => Color::from_rgba(248, 81, 73, 255),
            }
        } else {
            target_palette[cfg.target_color_idx].1
        };
        let is_cont = cfg.scenario.is_tracking() || cfg.scenario.is_switching();
        draw_arena(
            &targets,
            t_color,
            hit_idx,
            is_cont,
            cfg.quality,
            cfg.arena_bg,
            &galaxy_tex,
            custom_bg_tex.as_ref(),
        );
        if cfg.camera_view == CameraView::ThirdPerson {
            draw_third_person_avatar(player_pos, yaw, walk_phase, is_moving);
        }

        set_default_camera();

        // Draw 3D-projected HP bars above Target Switching / Pokeball targets
        if state == AppState::Playing && cfg.scenario.is_switching() {
            let sw_f = screen_width();
            let sh_f = screen_height();
            let mat = cam3d.matrix();
            for t in &targets {
                let world_pt = t.pos + vec3(0.0, t.radius + 0.30, 0.0);
                let ndc = mat.project_point3(world_pt);
                if ndc.z >= -1.0 && ndc.z <= 1.0 {
                    let sx = (ndc.x * 0.5 + 0.5) * sw_f;
                    let sy = (1.0 - (ndc.y * 0.5 + 0.5)) * sh_f;
                    let hp_ratio = (t.hp / t.max_hp).clamp(0.0, 1.0);
                    let bw = 46.0;
                    let bh = 6.0;
                    let bx = sx - bw * 0.5;
                    let by = sy - bh * 0.5;
                    draw_rectangle(bx - 1.0, by - 1.0, bw + 2.0, bh + 2.0, Color::from_rgba(10, 12, 16, 220));
                    draw_rectangle(bx, by, bw * hp_ratio, bh, Color::from_rgba(63, 185, 80, 255));
                }
            }
        }

        let sw = screen_width();
        let sh = screen_height();
        draw_rectangle(0.0, 0.0, sw, 42.0, Color::from_rgba(16, 20, 26, 235));
        draw_texture_ex(
            &logo_tex,
            10.0,
            7.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(28.0, 28.0)),
                ..Default::default()
            },
        );
        let acc = if is_cont {
            if track_ticks > 0 { (track_hits * 100) / track_ticks } else { 100 }
        } else if shots > 0 {
            (hits * 100) / shots
        } else {
            100
        };
        ui_text(
            &format!(
                "ZENIT AIM   |   {} ({})  |  Puntos: {}  |  Prec: {}%  |  Tiempo: {:.1}s  |  FPS: {}",
                cfg.profile.name(),
                cfg.camera_view.label(),
                score,
                acc,
                time_left,
                get_fps()
            ),
            46.0,
            27.0,
            19.0,
            WHITE,
        );

        if state != AppState::Playing && state != AppState::Welcome {
            let gx = sw - 146.0;
            let gy = 5.0;
            let gw = 134.0;
            let gh = 32.0;
            let (mx, my) = mouse_position();
            let hov = mx >= gx && mx <= gx + gw && my >= gy && my <= gy + gh;
            let bg = if show_settings {
                Color::from_rgba(255, 110, 195, 65)
            } else if hov {
                Color::from_rgba(48, 56, 70, 255)
            } else {
                Color::from_rgba(28, 34, 44, 255)
            };
            let brd = if show_settings || hov {
                Color::from_rgba(255, 110, 195, 255)
            } else {
                Color::from_rgba(88, 166, 255, 200)
            };
            draw_rectangle(gx, gy, gw, gh, bg);
            draw_rectangle_lines(gx, gy, gw, gh, 1.5, brd);

            // Draw crisp gear icon ("tuerquita")
            let cx = gx + 18.0;
            let cy = gy + gh * 0.5;
            for k in 0..8 {
                let a = (k as f32) * std::f32::consts::FRAC_PI_4;
                draw_line(
                    cx + a.cos() * 5.0,
                    cy + a.sin() * 5.0,
                    cx + a.cos() * 9.5,
                    cy + a.sin() * 9.5,
                    3.0,
                    WHITE,
                );
            }
            draw_circle(cx, cy, 6.2, WHITE);
            draw_circle(cx, cy, 2.8, Color::from_rgba(22, 27, 34, 255));
            ui_text("Ajustes", gx + 34.0, gy + 22.0, 17.0, WHITE);

            if hov && is_mouse_button_pressed(MouseButton::Left) {
                show_settings = !show_settings;
                if !show_settings {
                    cfg.save();
                }
            }
        }

        let crosshair_colors = [
            ("Verde", Color::from_rgba(0, 255, 140, 255)),
            ("Cian", Color::from_rgba(0, 220, 255, 255)),
            ("Blanco", WHITE),
            ("Rojo", Color::from_rgba(255, 85, 85, 255)),
        ];

        if state == AppState::Welcome {
            draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(12, 14, 22, 235));
            let logo_size = 240.0;
            draw_texture_ex(
                &logo_tex,
                sw * 0.5 - logo_size * 0.5,
                sh * 0.5 - 200.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(logo_size, logo_size)),
                    ..Default::default()
                },
            );
            let w_title = "Bienvenido a Zenit Aim";
            let t_dim = ui_measure(w_title, 40.0);
            ui_text(
                w_title,
                sw * 0.5 - t_dim.width * 0.5,
                sh * 0.5 + 80.0,
                40.0,
                Color::from_rgba(255, 110, 195, 255),
            );
            let w_sub = "Entrenador de punteria 3D ultra-ligero  ·  24 modos  ·  1ra y 3ra Persona";
            let s_dim = ui_measure(w_sub, 20.0);
            ui_text(
                w_sub,
                sw * 0.5 - s_dim.width * 0.5,
                sh * 0.5 + 116.0,
                20.0,
                LIGHTGRAY,
            );
            if ui_button(sw * 0.5 - 110.0, sh * 0.5 + 150.0, 220.0, 48.0, "CONTINUAR", false, true)
                || is_key_pressed(KeyCode::Enter)
                || is_key_pressed(KeyCode::Space)
            {
                state = AppState::Menu;
            }
            ui_text("GitHub: OwTin", sw - 165.0, sh - 18.0, 18.0, Color::from_rgba(165, 175, 195, 220));
        } else if state == AppState::Playing {
            draw_crosshair(
                sw,
                sh,
                cfg.crosshair_style,
                crosshair_colors[cfg.crosshair_color_idx].1,
            );
            let hint_txt = if cfg.camera_view == CameraView::ThirdPerson {
                "WASD: Mover  |  Espacio: Saltar  |  ESC: Menu  |  R: Reiniciar"
            } else {
                "ESC: Menu   |   R: Reiniciar   |   F11: Pantalla completa"
            };
            ui_text(hint_txt, sw - 540.0, sh - 14.0, 16.0, LIGHTGRAY);
        } else {
            draw_rectangle(0.0, 42.0, sw, sh - 42.0, Color::from_rgba(10, 13, 18, 205));
            // Subtle translucent background watermark logo
            let wm_size = (sh * 0.72).min(540.0);
            draw_texture_ex(
                &logo_tex,
                sw * 0.5 + 120.0 - wm_size * 0.5,
                sh * 0.5 + 20.0 - wm_size * 0.5,
                Color::new(1.0, 1.0, 1.0, 0.08),
                DrawTextureParams {
                    dest_size: Some(vec2(wm_size, wm_size)),
                    ..Default::default()
                },
            );

            let panel_w = 270.0;
            draw_rectangle(0.0, 42.0, panel_w, sh - 42.0, Color::from_rgba(20, 24, 31, 245));
            ui_text("PERFILES DE JUEGO", 16.0, 72.0, 18.0, Color::from_rgba(139, 148, 158, 255));

            for (i, prof) in GameProfile::all().iter().enumerate() {
                let y = 84.0 + i as f32 * 56.0;
                if ui_button(14.0, y, panel_w - 28.0, 48.0, prof.name(), cfg.profile == *prof, false) {
                    apply_profile(&mut cfg, *prof);
                    targets = reset_targets(&cfg);
                    cfg.save();
                }
                ui_text(prof.desc(), 24.0, y + 42.0, 12.0, Color::from_rgba(139, 148, 158, 255));
            }

            let card_x = panel_w + 28.0;
            let card_y = 52.0;
            let card_w = (sw - panel_w - 300.0).clamp(580.0, 760.0);
            draw_rectangle(card_x, card_y, card_w, 640.0, Color::from_rgba(22, 27, 34, 245));
            draw_rectangle_lines(card_x, card_y, card_w, 640.0, 1.5, Color::from_rgba(48, 54, 61, 255));
            draw_rectangle(card_x, card_y, card_w, 4.0, Color::from_rgba(88, 166, 255, 255));

            if show_settings {
                ui_text("Configuracion General", card_x + 22.0, card_y + 36.0, 28.0, Color::from_rgba(255, 110, 195, 255));
                ui_text("Tus ajustes se guardan automaticamente", card_x + 22.0, card_y + 62.0, 16.0, LIGHTGRAY);

                // Sensitivity (0.02 .. 6.00) + exact 0.01 step +/-
                ui_text(&format!("Sensibilidad: {:.2}", cfg.sens_scale), card_x + 22.0, card_y + 114.0, 18.0, WHITE);
                let new_sens = (ui_slider(card_x + 205.0, card_y + 94.0, 260.0, 28.0, cfg.sens_scale, 0.02, 6.00) * 100.0).round() / 100.0;
                if (new_sens - cfg.sens_scale).abs() > 0.001 {
                    cfg.sens_scale = new_sens;
                    cfg.save();
                }
                if ui_button(card_x + 480.0, card_y + 92.0, 38.0, 30.0, "-", false, false) {
                    cfg.sens_scale = (((cfg.sens_scale - 0.01) * 100.0).round() / 100.0).max(0.02);
                    cfg.save();
                }
                if ui_button(card_x + 524.0, card_y + 92.0, 38.0, 30.0, "+", false, false) {
                    cfg.sens_scale = (((cfg.sens_scale + 0.01) * 100.0).round() / 100.0).min(6.00);
                    cfg.save();
                }

                // FOV
                ui_text(&format!("FOV: {:.0}", cfg.fov_deg), card_x + 22.0, card_y + 160.0, 18.0, WHITE);
                let new_fov = ui_slider(card_x + 205.0, card_y + 140.0, 260.0, 28.0, cfg.fov_deg, 70.0, 120.0);
                if (new_fov - cfg.fov_deg).abs() > 0.5 {
                    cfg.fov_deg = new_fov;
                    cfg.save();
                }

                // Music Volume Slider + Hit Sound Feedback
                ui_text(&format!("Musica Jazz: {:.0}%", cfg.music_volume * 100.0), card_x + 22.0, card_y + 206.0, 18.0, WHITE);
                let new_vol = ui_slider(card_x + 205.0, card_y + 186.0, 150.0, 28.0, cfg.music_volume, 0.0, 1.0);
                if (new_vol - cfg.music_volume).abs() > 0.01 {
                    cfg.music_volume = new_vol;
                    cfg.save();
                }

                let hs_lbl = if cfg.hit_sound_enabled { "Sonido Hit: ON" } else { "Sonido Hit: OFF" };
                if ui_button(card_x + 368.0, card_y + 184.0, 134.0, 28.0, hs_lbl, cfg.hit_sound_enabled, false) {
                    cfg.hit_sound_enabled = !cfg.hit_sound_enabled;
                    cfg.save();
                }
                let hit_names = ["Click", "Cristal", "Laser", "Bip"];
                if ui_button(card_x + 508.0, card_y + 184.0, 94.0, 28.0, hit_names[cfg.hit_sound_idx], cfg.hit_sound_enabled, false) {
                    cfg.hit_sound_idx = (cfg.hit_sound_idx + 1) % hit_names.len();
                    cfg.save();
                    if cfg.hit_sound_enabled {
                        let _ = audio_tx.send(AudioCmd::PlayHit(cfg.hit_sound_idx, 1.0));
                    }
                }

                // Independent Target Color
                ui_text("Color Objetivos:", card_x + 22.0, card_y + 254.0, 18.0, WHITE);
                for (i, (tname, _)) in target_palette.iter().enumerate() {
                    let bx = card_x + 205.0 + i as f32 * 84.0;
                    if ui_button(bx, card_y + 234.0, 78.0, 28.0, tname, cfg.target_color_idx == i, false) {
                        cfg.target_color_idx = i;
                        cfg.save();
                    }
                }

                // Duration, Camera View & Fullscreen
                ui_text(&format!("Duracion: {:.0}s", cfg.duration_sec), card_x + 22.0, card_y + 302.0, 18.0, WHITE);
                if ui_button(card_x + 205.0, card_y + 282.0, 58.0, 28.0, "30s", cfg.duration_sec == 30.0, false) {
                    cfg.duration_sec = 30.0;
                    cfg.save();
                }
                if ui_button(card_x + 269.0, card_y + 282.0, 58.0, 28.0, "60s", cfg.duration_sec == 60.0, false) {
                    cfg.duration_sec = 60.0;
                    cfg.save();
                }
                if ui_button(card_x + 336.0, card_y + 282.0, 138.0, 28.0, cfg.camera_view.label(), cfg.camera_view == CameraView::ThirdPerson, false) {
                    cfg.camera_view = if cfg.camera_view == CameraView::FirstPerson {
                        CameraView::ThirdPerson
                    } else {
                        CameraView::FirstPerson
                    };
                    cfg.save();
                }
                let fs_lbl = if cfg.fullscreen { "Completa" } else { "Ventana" };
                if ui_button(card_x + 482.0, card_y + 282.0, 108.0, 28.0, fs_lbl, cfg.fullscreen, false) {
                    cfg.fullscreen = !cfg.fullscreen;
                    set_fullscreen(cfg.fullscreen);
                    cfg.save();
                }

                // FPS Limit
                let fps_label = if cfg.fps_limit == 0 { "Max".to_string() } else { cfg.fps_limit.to_string() };
                ui_text(&format!("FPS Max: {}", fps_label), card_x + 22.0, card_y + 350.0, 18.0, WHITE);
                let fps_opts = [(60, "60"), (120, "120"), (144, "144"), (240, "240"), (0, "Max")];
                for (i, (val, lbl)) in fps_opts.iter().enumerate() {
                    let bx = card_x + 205.0 + i as f32 * 68.0;
                    if ui_button(bx, card_y + 330.0, 62.0, 28.0, lbl, cfg.fps_limit == *val, false) {
                        cfg.fps_limit = *val;
                        cfg.save();
                    }
                }

                // Graphics Quality
                ui_text(&format!("Calidad: {}", cfg.quality.label()), card_x + 22.0, card_y + 398.0, 18.0, WHITE);
                let q_opts = [
                    (GraphicsQuality::Low, "Baja"),
                    (GraphicsQuality::Medium, "Media"),
                    (GraphicsQuality::High, "Alta"),
                ];
                for (i, (q, lbl)) in q_opts.iter().enumerate() {
                    let bx = card_x + 260.0 + i as f32 * 84.0;
                    if ui_button(bx, card_y + 378.0, 78.0, 28.0, lbl, cfg.quality == *q, false) {
                        cfg.quality = *q;
                        cfg.save();
                    }
                }

                // Arena Background
                let bg_opts = [
                    (ArenaBg::GreyGrid, "Gris Cuad."),
                    (ArenaBg::PinkGalaxy, "Galaxia Rosa"),
                    (ArenaBg::DarkNight, "Noche"),
                    (ArenaBg::CustomImage, "Imagen Propia"),
                ];
                ui_text("Fondo Arena:", card_x + 22.0, card_y + 446.0, 18.0, WHITE);
                for (i, (bg, lbl)) in bg_opts.iter().enumerate() {
                    let bx = card_x + 205.0 + (i % 2) as f32 * 168.0;
                    let by = card_y + 426.0 + (i / 2) as f32 * 34.0;
                    if ui_button(bx, by, 160.0, 28.0, lbl, cfg.arena_bg == *bg, false) {
                        cfg.arena_bg = *bg;
                        cfg.save();
                    }
                }
                if ui_button(card_x + 205.0, card_y + 496.0, 185.0, 30.0, "Elegir Imagen...", false, false) {
                    let tx = img_pick_tx.clone();
                    std::thread::spawn(move || {
                        let ps = "Add-Type -AssemblyName System.Windows.Forms; \
                            $dlg = New-Object System.Windows.Forms.OpenFileDialog; \
                            $dlg.Title = 'Elegir imagen de fondo para Zenit Aim'; \
                            $dlg.Filter = 'Imagenes (*.png;*.jpg;*.jpeg;*.bmp)|*.png;*.jpg;*.jpeg;*.bmp|Todos (*.*)|*.*'; \
                            if ($dlg.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { \
                                [Console]::Out.Write($dlg.FileName) \
                            }";
                        if let Ok(out) = std::process::Command::new("powershell")
                            .args(["-NoProfile", "-STA", "-WindowStyle", "Hidden", "-Command", ps])
                            .output()
                        {
                            let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
                            if !path.is_empty() {
                                let _ = tx.send(path);
                            }
                        }
                    });
                }
                let img_name = if cfg.custom_bg_path.is_empty() {
                    "Ninguna".to_string()
                } else {
                    std::path::Path::new(&cfg.custom_bg_path)
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "Imagen".to_string())
                };
                ui_text(&img_name, card_x + 402.0, card_y + 516.0, 15.0, LIGHTGRAY);

                if ui_button(card_x + 22.0, card_y + 560.0, 240.0, 44.0, "LISTO Y GUARDAR", false, true) {
                    cfg.save();
                    show_settings = false;
                }
            } else {
                let title = if state == AppState::Finished { "Ronda Terminada" } else { cfg.profile.name() };
                ui_text(title, card_x + 22.0, card_y + 36.0, 28.0, Color::from_rgba(88, 166, 255, 255));
                ui_text(
                    &format!("{}  ·  {}  ({})", cfg.category.label(), cfg.scenario.label(), cfg.difficulty.label()),
                    card_x + 22.0,
                    card_y + 64.0,
                    18.0,
                    LIGHTGRAY,
                );

                if state == AppState::Finished {
                    ui_text(
                        &format!("Puntos: {}   |   Precision: {}%   |   Eliminaciones: {}", score, acc, hits),
                        card_x + 22.0,
                        card_y + 96.0,
                        20.0,
                        Color::from_rgba(63, 185, 80, 255),
                    );
                }

                // 4 Category Tabs in 1 row
                ui_text("Categoria:", card_x + 22.0, card_y + 124.0, 17.0, GRAY);
                let cat_w = (card_w - 68.0) / 4.0;
                for (i, cat) in Category::all().iter().enumerate() {
                    let bx = card_x + 22.0 + i as f32 * (cat_w + 8.0);
                    let by = card_y + 134.0;
                    if ui_button(bx, by, cat_w, 34.0, cat.label(), cfg.category == *cat, false) {
                        cfg.profile = GameProfile::Custom;
                        cfg.category = *cat;
                        cfg.scenario = Scenario::by_category(*cat)[0];
                        targets = reset_targets(&cfg);
                    }
                }

                // Scenarios for selected category (3 columns x up to 4 rows)
                ui_text("Escenario:", card_x + 22.0, card_y + 196.0, 17.0, GRAY);
                let sc_w = (card_w - 60.0) / 3.0;
                for (i, sc) in Scenario::by_category(cfg.category).iter().enumerate() {
                    let bx = card_x + 22.0 + (i % 3) as f32 * (sc_w + 8.0);
                    let by = card_y + 206.0 + (i / 3) as f32 * 36.0;
                    if ui_button(bx, by, sc_w, 30.0, sc.label(), cfg.scenario == *sc, false) {
                        cfg.profile = GameProfile::Custom;
                        cfg.scenario = *sc;
                        targets = reset_targets(&cfg);
                    }
                }

                // Difficulty selector
                ui_text("Dificultad:", card_x + 22.0, card_y + 402.0, 18.0, WHITE);
                let diffs = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard];
                for (i, d) in diffs.iter().enumerate() {
                    let bx = card_x + 150.0 + i as f32 * 124.0;
                    if ui_button(bx, card_y + 378.0, 114.0, 34.0, d.label(), cfg.difficulty == *d, false) {
                        cfg.difficulty = *d;
                        targets = reset_targets(&cfg);
                        cfg.save();
                    }
                }

                // Start button
                if ui_button(card_x + 22.0, card_y + 560.0, 240.0, 48.0, "INICIAR (Clic)", false, true) {
                    cfg.save();
                    targets = reset_targets(&cfg);
                    time_left = cfg.duration_sec;
                    score = 0;
                    hits = 0;
                    shots = 0;
                    track_ticks = 0;
                    track_hits = 0;
                    yaw = -std::f32::consts::FRAC_PI_2;
                    pitch = 0.0;
                    player_pos = vec3(0.0, 3.2, 2.0);
                    player_vy = 0.0;
                    state = AppState::Playing;
                    set_cursor_grab(true);
                    show_mouse(false);
                }
            }

            // Separate Right-Side Panel: Crosshair Config + Live Crosshair Preview + Live Scenario Preview
            let rx = card_x + card_w + 18.0;
            let rw = (sw - rx - 18.0).max(240.0);
            if sw >= card_x + card_w + 260.0 {
                // Box 1: Crosshair Panel + Live Preview
                draw_rectangle(rx, card_y, rw, 290.0, Color::from_rgba(22, 27, 34, 245));
                draw_rectangle_lines(rx, card_y, rw, 290.0, 1.5, Color::from_rgba(48, 54, 61, 255));
                draw_rectangle(rx, card_y, rw, 4.0, Color::from_rgba(255, 110, 195, 255));
                draw_text("MIRA (RETICULA)", rx + 14.0, card_y + 28.0, 18.0, Color::from_rgba(255, 110, 195, 255));

                let pv_x = rx + 14.0;
                let pv_y = card_y + 40.0;
                let pv_w = rw - 28.0;
                let pv_h = 110.0;
                draw_rectangle(pv_x, pv_y, pv_w, pv_h, Color::from_rgba(14, 17, 24, 255));
                draw_rectangle_lines(pv_x, pv_y, pv_w, pv_h, 1.0, Color::from_rgba(48, 54, 61, 255));
                draw_circle(pv_x + pv_w * 0.5, pv_y + pv_h * 0.5, 18.0, t_color);
                draw_crosshair_at(
                    pv_x + pv_w * 0.5,
                    pv_y + pv_h * 0.5,
                    cfg.crosshair_style,
                    crosshair_colors[cfg.crosshair_color_idx].1,
                );

                let ch_styles = [CrosshairStyle::Dot, CrosshairStyle::Cross, CrosshairStyle::CrossDot];
                let btn_w = (rw - 36.0) / 3.0;
                for (i, st) in ch_styles.iter().enumerate() {
                    if ui_button(rx + 14.0 + i as f32 * (btn_w + 4.0), card_y + 162.0, btn_w, 30.0, st.label(), cfg.crosshair_style == *st, false) {
                        cfg.crosshair_style = *st;
                    }
                }
                let cbtn_w = (rw - 40.0) / 4.0;
                for (i, (cname, _)) in crosshair_colors.iter().enumerate() {
                    if ui_button(rx + 14.0 + i as f32 * (cbtn_w + 4.0), card_y + 202.0, cbtn_w, 28.0, cname, cfg.crosshair_color_idx == i, false) {
                        cfg.crosshair_color_idx = i;
                    }
                }

                // Box 2: Live Scenario Preview
                let sc_y = card_y + 306.0;
                draw_rectangle(rx, sc_y, rw, 290.0, Color::from_rgba(22, 27, 34, 245));
                draw_rectangle_lines(rx, sc_y, rw, 290.0, 1.5, Color::from_rgba(48, 54, 61, 255));
                draw_rectangle(rx, sc_y, rw, 4.0, Color::from_rgba(88, 166, 255, 255));
                draw_text("PREVIEW ESCENARIO", rx + 14.0, sc_y + 28.0, 18.0, Color::from_rgba(88, 166, 255, 255));
                draw_text(cfg.scenario.label(), rx + 14.0, sc_y + 50.0, 15.0, LIGHTGRAY);
                draw_scenario_preview(rx + 14.0, sc_y + 62.0, rw - 28.0, 210.0, cfg.scenario, t_color, preview_time);
            }

            ui_text("GitHub: OwTin", sw - 165.0, sh - 18.0, 18.0, Color::from_rgba(165, 175, 195, 220));
        }

        if cfg.fps_limit > 0 {
            let target_dt = std::time::Duration::from_secs_f64(1.0 / cfg.fps_limit as f64);
            let elapsed = frame_start.elapsed();
            if elapsed < target_dt {
                std::thread::sleep(target_dt - elapsed);
            }
        }

        next_frame().await;
    }
}
