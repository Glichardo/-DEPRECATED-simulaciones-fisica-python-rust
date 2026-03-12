use std::io::{self, Write};

fn main() {
    println!("Simulación de movimientos:");
    println!("¿Quieres simular un 'MRU' o un 'MRUA'?");
    
    let mut option = String::new();
    io::stdin().read_line(&mut option).unwrap();
    let option = option.trim().to_lowercase();

    let mut input = String::new();

    if option == "mru" {
        print!("Posición inicial (m): ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input).unwrap();
        let x0: f64 = input.trim().parse().unwrap_or(0.0);
        input.clear();

        print!("Velocidad constante (m/s): ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input).unwrap();
        let v: f64 = input.trim().parse().unwrap_or(0.0);
        input.clear();

        print!("Tiempo (s): ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input).unwrap();
        let t_max: f64 = input.trim().parse().unwrap_or(0.0);

        let mut t = 0.0;
        while t <= t_max {
            let x = x0 + v * t;
            println!("t={:.2}s  x={:.4} m  v={:.4} m/s", t, x, v);
            t += 0.05;
        }
    } else if option == "mrua" {
        print!("Posición inicial (m): ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input).unwrap();
        let x0: f64 = input.trim().parse().unwrap_or(0.0);
        input.clear();

        print!("Velocidad inicial (m/s): ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input).unwrap();
        let v0: f64 = input.trim().parse().unwrap_or(0.0);
        input.clear();

        print!("Aceleración (m/s²): ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input).unwrap();
        let a: f64 = input.trim().parse().unwrap_or(0.0);
        input.clear();

        print!("Tiempo (s): ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input).unwrap();
        let t_max: f64 = input.trim().parse().unwrap_or(0.0);

        let mut t = 0.0;
        while t <= t_max {
            let x = x0 + v0 * t + 0.5 * a * t * t;
            let v = v0 + a * t;
            println!("t={:.2}s  x={:.4} m  v={:.4} m/s  a={:.4} m/s²", t, x, v, a);
            t += 0.05;
        }
    } else {
        println!("Opción no válida.");
    }
}