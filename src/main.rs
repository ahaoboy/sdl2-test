use sdl2::{
    Sdl,
    controller::{Axis, Button, GameController},
    event::Event,
};
fn normalize_axis(axis: Axis, value: i16) -> f32 {
    match axis {
        Axis::TriggerLeft | Axis::TriggerRight => {
            value as f32 / 32767.0 // 0.0 .. 1.0
        }
        _ => {
            value as f32 / 32768.0 // -1.0 .. 1.0
        }
    }
}
fn main() -> Result<(), String> {
    // 1. 初始化 SDL
    let sdl_context: Sdl = sdl2::init()?;
    let _video = sdl_context.video()?; // 必须有 video 子系统
    let game_controller_subsystem = sdl_context.game_controller()?;

    // 2. 打开第一个可用手柄
    let mut controller: Option<GameController> = None;

    for i in 0..game_controller_subsystem.num_joysticks()? {
        if game_controller_subsystem.is_game_controller(i) {
            controller = Some(game_controller_subsystem.open(i).unwrap());
            println!("Gamepad connected: {}", controller.as_ref().unwrap().name());
            break;
        }
    }

    if controller.is_none() {
        println!("No game controller found.");
        return Ok(());
    }

    // 3. 事件循环
    let mut event_pump = sdl_context.event_pump()?;

    println!("Listening for gamepad events...");

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                // ===== 按键 =====
                Event::ControllerButtonDown { button, .. } => {
                    println!("Button DOWN: {:?}", button);
                }
                Event::ControllerButtonUp { button, .. } => {
                    println!("Button UP  : {:?}", button);
                }

                // ===== 摇杆 / 扳机 =====
                Event::ControllerAxisMotion { axis, value, .. } => {
                    println!("Axis {:?} = {:.3}", axis, normalize_axis(axis, value));
                }

                // ===== 退出 =====
                Event::Quit { .. } => break 'running,

                _ => {}
            }
        }

        std::thread::sleep(std::time::Duration::from_millis(8));
    }

    Ok(())
}
