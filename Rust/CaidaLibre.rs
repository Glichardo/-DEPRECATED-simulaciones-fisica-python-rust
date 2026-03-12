use std::io::{self, Write};

fn main() {
    println!("Caída libre o lanzamiento");

    let mut input = String::new();

    print!("Introduce la altura del objeto: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut input).unwrap();
    let height: f64 = input.trim().parse().unwrap_or(0.0);
    input.clear();

    print!("Introduce la velocidad inicial (0=caída, neg=abajo, pos=arriba): ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut input).unwrap();
    let initial_velocity: f64 = input.trim().parse().unwrap_or(0.0);
    input.clear();

    let mut gravity = 9.80665;
    println!("La gravedad es 9,80665 m/s². ¿Quieres cambiarlo? [s/n]");
    io::stdin().read_line(&mut input).unwrap();
    if input.trim().to_lowercase() == "s" {
        input.clear();
        print!("Introduce el nuevo valor de la gravedad: ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input).unwrap();
        gravity = input.trim().parse::<f64>().unwrap_or(9.80665).abs();
    }
    input.clear();

    if initial_velocity == 0.0 {
        let time = (2.0 * height / gravity).sqrt();
        println!("El tiempo de caída es de: {}s.", time);
        let final_velocity = gravity * time;
        println!("La velocidad final del objeto es de: {}m/s.", final_velocity);
    } else if initial_velocity < 0.0 {
        let final_velocity = -(initial_velocity.powi(2) + (2.0 * gravity * height)).sqrt();
        println!("La velocidad final del objeto es de: {}m/s.", final_velocity);
        let time = (final_velocity - initial_velocity) / (-gravity);
        println!("El tiempo de caída es de: {}s.", time);
    } else {
        let max_height = height + initial_velocity.powi(2) / (2.0 * gravity);
        println!("La altura máxima alcanzada es de: {} m.", max_height);
        let rise_time = initial_velocity / gravity;
        println!("El tiempo de subida es de: {} s.", rise_time);
        let final_velocity = (2.0 * gravity * max_height).sqrt();
        println!("La velocidad final al tocar el suelo es de: {} m/s.", final_velocity);
        let time = rise_time + (2.0 * max_height / gravity).sqrt();
        println!("El tiempo total de vuelo es de: {} s.", time);
    }
}