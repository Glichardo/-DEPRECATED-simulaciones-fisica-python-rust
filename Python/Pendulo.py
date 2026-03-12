import math

def main():
    print("Péndulo simple")

    mass = float(input("Introduce la masa (en kilogramos): "))
    length = float(input("Introduce la longitud del hilo (en metros): "))
    
    # El código original pide un boolean pero no lo usa en la lógica de cálculo
    has_friction_input = input("¿Hay resistencia con el aire? [true/false]: ")
    
    initial_angle = float(input("Introduce ángulo inicial (en radianes): "))

    gravity = 9.80665
    print(f"La gravedad se tomará como {gravity}m/s². ¿Quieres cambiarlo? [s/n]")
    option = input()
    if option.lower() == "s":
        gravity = float(input())
        if gravity < 0:
            gravity = abs(gravity)

    max_time = float(input("Dime cuántos segundos dura la simulación (comenzando en el instante t=0s): "))

    omega = math.sqrt(gravity / length)

    print("Simulación (t, ángulo[rad], velocidad angular[rad/s], momento angular[kg·m²/s]):")

    t = 0.0
    while t <= max_time:
        angle = initial_angle * math.cos(omega * t)
        angular_velocity = -initial_angle * omega * math.sin(omega * t)
        l_ang = mass * length * length * angular_velocity

        print(f"t={t:.5f}s  θ={angle:.4f} rad  ω={angular_velocity:.4f} rad/s  L={l_ang:.4f} kg·m²/s")
        
        t += 0.05

if __name__ == "__main__":
    main()