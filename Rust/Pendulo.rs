use std::io::{self, Write};

fn main() {
    println!("Péndulo simple");
    let mut input = String::new();

    print!("Introduce la masa (kg): ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut input).unwrap();
    let mass: f64 = input.trim().parse().unwrap_or(0.0);
    input.clear();

    print!("Introduce la longitud (m): ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut input).unwrap();
    let length: f64 = input.trim().parse().unwrap_or(0.0);
    input.clear();

    print!("¿Hay resistencia con el aire? [true/false]: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut input).unwrap();
    // Se lee pero no afecta a la lógica según el original
    input.clear();

    print!("Introduce ángulo inicial (rad): ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut input).unwrap();
    let initial_angle: f64 = input.trim().parse().unwrap_or(0.0);
    input.clear();

    let mut gravity = 9.80665;
    println!("Gravedad: 9,80665 m/s². ¿Cambiar? [s/n]");
    io::stdin().read_line(&mut input).unwrap();
    if input.trim().to_lowercase() == "s" {
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        gravity = input.trim().parse::<f64>().unwrap_or(9.80665).abs();
    }
    input.clear();

    print!("Duración simulación (s): ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut input).unwrap();
    let max_time: f64 = input.trim().parse().unwrap_or(0.0);

    let omega = (gravity / length).sqrt();
    println!("Simulación (t, θ, ω, L):");

    let mut t = 0.0;
    while t <= max_time {
        let angle = initial_angle * (omega * t).cos();
        let angular_velocity = -initial_angle * omega * (omega * t).sin();
        let l_ang = mass * length * length * angular_velocity;

        println!("t={:.5}s  θ={:.4} rad  ω={:.4} rad/s  L={:.4} kg·m²/s", t, angle, angular_velocity, l_ang);
        t += 0.05;
    }
}