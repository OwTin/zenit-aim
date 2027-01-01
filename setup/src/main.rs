#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use macroquad::prelude::*;
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

static UI_FONT: OnceLock<Option<Font>> = OnceLock::new();
static APP_BYTES: &[u8] = include_bytes!("../../target/release/kovaaks-aim-lite.exe");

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

fn window_conf() -> Conf {
    let mut small = [0u8; 16 * 16 * 4];
    let mut medium = [0u8; 32 * 32 * 4];
    let mut big = [0u8; 64 * 64 * 4];
    small.copy_from_slice(include_bytes!("../../assets/icon16.rgba"));
    medium.copy_from_slice(include_bytes!("../../assets/icon32.rgba"));
    big.copy_from_slice(include_bytes!("../../assets/icon64.rgba"));

    Conf {
        window_title: "Zenit Aim - Instalador (Setup)".to_owned(),
        window_width: 620,
        window_height: 440,
        window_resizable: false,
        fullscreen: false,
        icon: Some(miniquad::conf::Icon { small, medium, big }),
        ..Default::default()
    }
}

fn ui_button(x: f32, y: f32, w: f32, h: f32, label: &str, accent: bool) -> bool {
    let (mx, my) = mouse_position();
    let hovered = mx >= x && mx <= x + w && my >= y && my <= y + h;
    let bg = if accent {
        if hovered { Color::from_rgba(46, 160, 67, 255) } else { Color::from_rgba(35, 134, 54, 255) }
    } else if hovered {
        Color::from_rgba(45, 52, 64, 255)
    } else {
        Color::from_rgba(28, 33, 42, 255)
    };
    let border = if accent {
        Color::from_rgba(63, 185, 80, 255)
    } else if hovered {
        Color::from_rgba(255, 110, 195, 255)
    } else {
        Color::from_rgba(58, 66, 78, 255)
    };

    draw_rectangle(x, y, w, h, bg);
    draw_rectangle_lines(x, y, w, h, 1.5, border);
    let font = UI_FONT.get().and_then(|f| f.as_ref());
    let dim = measure_text(label, font, 18, 1.0);
    ui_text(label, x + (w - dim.width) * 0.5, y + h * 0.64, 18.0, WHITE);

    hovered && is_mouse_button_pressed(MouseButton::Left)
}

fn ui_checkbox(x: f32, y: f32, label: &str, checked: &mut bool) {
    let (mx, my) = mouse_position();
    let hovered = mx >= x && mx <= x + 320.0 && my >= y && my <= y + 24.0;
    draw_rectangle(x, y + 2.0, 20.0, 20.0, Color::from_rgba(20, 24, 31, 255));
    draw_rectangle_lines(
        x,
        y + 2.0,
        20.0,
        20.0,
        1.5,
        if *checked || hovered { Color::from_rgba(255, 110, 195, 255) } else { Color::from_rgba(78, 86, 98, 255) },
    );
    if *checked {
        draw_rectangle(x + 4.0, y + 6.0, 12.0, 12.0, Color::from_rgba(255, 110, 195, 255));
    }
    ui_text(label, x + 30.0, y + 18.0, 17.0, LIGHTGRAY);

    if hovered && is_mouse_button_pressed(MouseButton::Left) {
        *checked = !*checked;
    }
}

fn default_install_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        PathBuf::from(local).join("Programs").join("Zenit Aim")
    } else {
        PathBuf::from("C:\\Zenit Aim")
    }
}

fn run_install(
    install_dir: &PathBuf,
    desktop_shortcut: bool,
    start_menu_shortcut: bool,
) -> Result<PathBuf, String> {
    std::fs::create_dir_all(install_dir)
        .map_err(|e| format!("No se pudo crear la carpeta: {}", e))?;

    let exe_path = install_dir.join("Zenit Aim.exe");
    std::fs::write(&exe_path, APP_BYTES)
        .map_err(|e| format!("No se pudo escribir Zenit Aim.exe: {}", e))?;

    let exe_str = exe_path.to_string_lossy().replace('\'', "''");
    let dir_str = install_dir.to_string_lossy().replace('\'', "''");

    let mut ps_cmds = Vec::new();
    ps_cmds.push("$ws = New-Object -ComObject WScript.Shell".to_string());

    if desktop_shortcut {
        ps_cmds.push(format!(
            "$s = $ws.CreateShortcut((Join-Path ([Environment]::GetFolderPath('Desktop')) 'Zenit Aim.lnk')); $s.TargetPath = '{exe_str}'; $s.WorkingDirectory = '{dir_str}'; $s.IconLocation = '{exe_str},0'; $s.Save()"
        ));
    }

    if start_menu_shortcut {
        ps_cmds.push(format!(
            "$sm = Join-Path ([Environment]::GetFolderPath('Programs')) 'Zenit Aim.lnk'; $s2 = $ws.CreateShortcut($sm); $s2.TargetPath = '{exe_str}'; $s2.WorkingDirectory = '{dir_str}'; $s2.IconLocation = '{exe_str},0'; $s2.Save()"
        ));
    }

    // Register in Windows Installed Apps (Current User, no admin needed)
    let uninst_cmd = format!("powershell -NoProfile -Command \"Remove-Item -Recurse -Force '{dir_str}'; Remove-Item 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ZenitAim' -Force -ErrorAction SilentlyContinue\"");
    let uninst_escaped = uninst_cmd.replace('"', "`\"");
    ps_cmds.push("$reg = 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ZenitAim'".to_string());
    ps_cmds.push("New-Item -Path $reg -Force | Out-Null".to_string());
    ps_cmds.push("Set-ItemProperty -Path $reg -Name 'DisplayName' -Value 'Zenit Aim (Alpha)'".to_string());
    ps_cmds.push("Set-ItemProperty -Path $reg -Name 'DisplayVersion' -Value '0.1.0'".to_string());
    ps_cmds.push("Set-ItemProperty -Path $reg -Name 'Publisher' -Value 'OwTin'".to_string());
    ps_cmds.push(format!("Set-ItemProperty -Path $reg -Name 'DisplayIcon' -Value '{exe_str},0'"));
    ps_cmds.push(format!("Set-ItemProperty -Path $reg -Name 'InstallLocation' -Value '{dir_str}'"));
    ps_cmds.push(format!("Set-ItemProperty -Path $reg -Name 'UninstallString' -Value \"{uninst_escaped}\""));

    let script = ps_cmds.join("; ");
    let _ = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .status();

    Ok(exe_path)
}

#[derive(PartialEq)]
enum Step {
    Ready,
    Done,
    Error(String),
}

#[macroquad::main(window_conf)]
async fn main() {
    let font_loaded = load_ttf_font_from_bytes(include_bytes!("C:\\Windows\\Fonts\\comicbd.ttf")).ok();
    let _ = UI_FONT.set(font_loaded);

    let logo_tex = Texture2D::from_file_with_format(
        include_bytes!("../../assets/logo.png"),
        Some(ImageFormat::Png),
    );
    logo_tex.set_filter(FilterMode::Linear);

    let install_dir = default_install_dir();
    let mut desktop_shortcut = true;
    let mut start_menu_shortcut = true;
    let mut launch_after = true;
    let mut step = Step::Ready;
    let mut installed_exe: Option<PathBuf> = None;

    loop {
        clear_background(Color::from_rgba(16, 20, 26, 255));
        let sw = screen_width();
        let sh = screen_height();

        // Top accent bar
        draw_rectangle(0.0, 0.0, sw, 4.0, Color::from_rgba(255, 110, 195, 255));

        // Left branding strip
        draw_rectangle(0.0, 4.0, 165.0, sh - 4.0, Color::from_rgba(20, 24, 32, 255));
        draw_texture_ex(
            &logo_tex,
            22.0,
            40.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(120.0, 120.0)),
                ..Default::default()
            },
        );
        ui_text("ZENIT AIM", 28.0, 190.0, 22.0, Color::from_rgba(255, 110, 195, 255));
        ui_text("Alpha v0.1.0", 36.0, 214.0, 15.0, GRAY);
        ui_text("GitHub: OwTin", 28.0, sh - 20.0, 14.0, Color::from_rgba(139, 148, 158, 255));

        let cx = 190.0;

        match &step {
            Step::Ready => {
                ui_text("Instalador de Zenit Aim", cx, 50.0, 26.0, WHITE);
                ui_text(
                    "Entrenador de punteria 3D ultra-ligero (39 modos).",
                    cx,
                    78.0,
                    16.0,
                    LIGHTGRAY,
                );
                ui_text(
                    "Nota: Esta en Alpha y podria tener ciertos errores.",
                    cx,
                    100.0,
                    14.0,
                    Color::from_rgba(210, 153, 34, 255),
                );

                ui_text("Carpeta de instalacion:", cx, 142.0, 16.0, GRAY);
                draw_rectangle(cx, 152.0, sw - cx - 24.0, 32.0, Color::from_rgba(24, 28, 36, 255));
                draw_rectangle_lines(cx, 152.0, sw - cx - 24.0, 32.0, 1.0, Color::from_rgba(48, 54, 61, 255));
                ui_text(&install_dir.to_string_lossy(), cx + 10.0, 173.0, 14.0, WHITE);

                ui_checkbox(cx, 210.0, "Crear acceso directo en el Escritorio", &mut desktop_shortcut);
                ui_checkbox(cx, 246.0, "Crear acceso directo en Menu Inicio", &mut start_menu_shortcut);
                ui_checkbox(cx, 282.0, "Iniciar Zenit Aim al finalizar", &mut launch_after);

                if ui_button(sw - 170.0, sh - 60.0, 146.0, 40.0, "INSTALAR", true) {
                    match run_install(&install_dir, desktop_shortcut, start_menu_shortcut) {
                        Ok(p) => {
                            installed_exe = Some(p);
                            step = Step::Done;
                        }
                        Err(e) => {
                            step = Step::Error(e);
                        }
                    }
                }
                if ui_button(sw - 300.0, sh - 60.0, 118.0, 40.0, "Cancelar", false) {
                    break;
                }
            }
            Step::Done => {
                ui_text("Instalacion completada!", cx, 66.0, 28.0, Color::from_rgba(63, 185, 80, 255));
                ui_text("Zenit Aim se instalo correctamente en tu PC.", cx, 106.0, 17.0, WHITE);
                ui_text(&format!("Ruta: {}", install_dir.to_string_lossy()), cx, 144.0, 14.0, LIGHTGRAY);

                if ui_button(sw - 180.0, sh - 60.0, 156.0, 40.0, "FINALIZAR", true) {
                    if launch_after {
                        if let Some(ref p) = installed_exe {
                            let _ = Command::new(p).current_dir(&install_dir).spawn();
                        }
                    }
                    break;
                }
            }
            Step::Error(err) => {
                ui_text("Error en la instalacion", cx, 66.0, 26.0, Color::from_rgba(248, 81, 73, 255));
                ui_text(err, cx, 110.0, 15.0, LIGHTGRAY);
                if ui_button(sw - 160.0, sh - 60.0, 136.0, 40.0, "Cerrar", false) {
                    break;
                }
            }
        }

        next_frame().await;
    }
}
