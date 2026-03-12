import math

def main():
    print("Simulación de movimientos:")
    print("¿Quieres simular un 'MRU' o un 'MRUA'?")

    option = input()

    if option.lower() == "mru":
        print("Introduce la posición inicial (en metros):")
        initial_position = float(input())

        print("Introduce la velocidad constante (en m/s):")
        constant_speed = float(input())

        print("Introduce el tiempo de la simulación (en segundos):")
        time_limit = float(input())

        print("Simulación MRU (t, x[m], v[m/s]):")
        t = 0.0
        while t <= time_limit:
            position = initial_position + (constant_speed * t)
            print(f"t={t:.2f}s  x={position:.4f} m  v={constant_speed:.4f} m/s")
            t += 0.05

    elif option.lower() == "mrua":
        print("Introduce la posición inicial (en metros):")
        initial_position = float(input())

        print("Introduce la velocidad inicial (en m/s):")
        initial_speed = float(input())

        print("Introduce la aceleración (en m/s²):")
        acceleration = float(input())

        print("Introduce el tiempo de la simulación (en segundos):")
        time_limit = float(input())

        print("Simulación MRUA (t, x[m], v[m/s], a[m/s²]):")
        t = 0.0
        while t <= time_limit:
            position = initial_position + initial_speed * t + 0.5 * acceleration * t * t
            speed = initial_speed + acceleration * t
            print(f"t={t:.2f}s  x={position:.4f} m  v={speed:.4f} m/s  a={acceleration:.4f} m/s²")
            t += 0.05
            
    else:
        print("Opción no válida. Por favor escribe 'MRU' o 'MRUA'.")

if __name__ == "__main__":
    main()