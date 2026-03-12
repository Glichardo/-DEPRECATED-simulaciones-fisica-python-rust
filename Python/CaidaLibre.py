import math

def main():
    print("Caída libre o lanzamiento")

    height = float(input("Introduce la altura del objeto: "))
    initial_velocity = float(input("Introduce la velocidad inicial: "))
    
    gravity = 9.80665
    print(f"La gravedad se tomará como {gravity} m/s². ¿Quieres cambiarlo? [s/n]")
    option = input()

    if option.lower() == "s":
        gravity = float(input())
        if gravity < 0:
            gravity = abs(gravity)

    if initial_velocity == 0:
        time = math.sqrt((2 * height) / gravity)
        print("El tiempo de caída es de: " + str(time) + "s.")
        final_velocity = gravity * time
        print("La velocidad final del objeto es de: " + str(final_velocity) + "m/s.")

    elif initial_velocity < 0:
        final_velocity = -math.sqrt(math.pow(initial_velocity, 2) + (2 * gravity * height))
        print("La velocidad final del objeto es de: " + str(final_velocity) + "m/s.")
        time = ((final_velocity - initial_velocity) / (-gravity))
        print("El tiempo de caída es de: " + str(time) + "s.")

    elif initial_velocity > 0:
        max_height = height + math.pow(initial_velocity, 2) / (2 * gravity)
        print("La altura máxima alcanzada es de: " + str(max_height) + " m.")
        rise_time = initial_velocity / gravity
        print("El tiempo de suibida es de: " + str(rise_time) + " s.")
        final_velocity = math.sqrt(2 * gravity * max_height)
        print("La velocidad final del objeto al tocar el suelo es de: " + str(final_velocity) + " m/s.")
        time = rise_time + math.sqrt(2 * max_height / gravity)
        print("El tiempo total de vuelo es de: " + str(time) + " s.")

if __name__ == "__main__":
    main()