"""Poses de juego del narrador de perfil (#69): reposo, caminar (4), saltar, trepar por cuerda (2).
Desplazamientos en metros por nodo del esqueleto de narrador3d (adelante = -y)."""
import json, math, subprocess, sys
sys.path.insert(0, '/home/claude/art3d')
POSES = {}
POSES['reposo'] = {}
def paso(p, S=0.25, frontal=False):
    """Un andar natural en 8 tiempos (p en [0,1), contacto del pie izquierdo en 0): el pie de apoyo
    se queda en el suelo y va hacia atrás; el otro despega, dobla la rodilla y llega estirado con el talón;
    la cadera baja en el contacto y sube al pasar; los brazos van al revés que las piernas, codo blando."""
    def pierna(q):
        if q < 0.5:   # apoyo: de delante a detrás, pie en el suelo; la rodilla cede un poco al recibir el peso
            y = -S + 2 * S * (q / 0.5); z = 0.0
            ry = 0.42 * y - 0.035 * math.sin(math.pi * q / 0.5) ** 0.5 * (q < 0.25); rz = 0.0
            if q > 0.4: z = 0.05 * (q - 0.4) / 0.1    # el talón se levanta antes de despegar
        else:         # vuelo: de detrás a delante, sube y dobla la rodilla, llega estirada
            u = (q - 0.5) / 0.5; e = 0.5 - 0.5 * math.cos(math.pi * u)
            alto = 0.17 if frontal else 0.1     # de frente la zancada va en profundidad: se nota por el pie que sube
            y = S - 2 * S * e; z = 0.05 * (1 - u) + alto * math.sin(math.pi * u)
            ry = 0.5 * y - (0.14 if frontal else 0.09) * math.sin(math.pi * u); rz = (0.15 if frontal else 0.07) * math.sin(math.pi * u)
        return (0, y, z), (0, ry, rz)
    pi, ri = pierna(p % 1.0); pd, rd = pierna((p + 0.5) % 1.0)
    bob = -0.022 * math.cos(4 * math.pi * p)          # baja con los dos pies en el suelo, sube al pasar
    lean = -0.025                                      # el pecho va un poco por delante de la cadera
    bi = 0.16 * math.cos(2 * math.pi * p); bd = -bi   # brazo izquierdo atrás cuando el pie izquierdo va delante
    n = {11: ri, 12: pi, 14: rd, 15: pd,
         10: (0, 0.1 * pi[1], 0), 13: (0, 0.1 * pd[1], 0),
         0: (0, 0, bob), 1: (0, lean * 0.4, bob), 2: (0, lean, bob), 3: (0, lean * 1.2, bob), 4: (0, lean, bob), 7: (0, lean, bob)}
    for c, m, b in ((5, 6, bi), (8, 9, bd)):
        adel = max(0, -b)
        n[c] = (0, lean + 0.45 * b, bob + 0.01 * adel)
        n[m] = (0, lean + b - 0.03, bob + 0.03 + (0.3 if frontal else 0.18) * adel * adel / 0.16)   # el codo se dobla al ir hacia delante
    if frontal:   # de frente y de espaldas: el peso pasa de un pie al otro, el cuerpo se mece a los lados
        lado = -0.03 * math.sin(2 * math.pi * p)
        for i in range(10):
            x, y, z = n.get(i, (0, 0, 0)); n[i] = (x + lado, y, z)
    return n

for k in range(8):
    POSES[f'caminar8_{k + 1}'] = paso(k / 8)
for k in range(8):   # el mismo andar visto de frente, de espaldas o en diagonal
    POSES[f'caminarF8_{k + 1}'] = paso(k / 8, frontal=True)
for k in range(4):   # la hoja de 8 celdas usa 4 tiempos: contacto, paso, contacto, paso
    POSES[f'caminar_{k + 1}'] = paso(k / 4)
POSES['saltar'] = {11: (0, -0.2, 0.25), 12: (0, -0.02, 0.32), 14: (0, -0.12, 0.2), 15: (0, 0.06, 0.28),
                   5: (0, -0.1, 0.15), 6: (0, -0.15, 0.35), 8: (0, -0.1, 0.15), 9: (0, -0.15, 0.35)}
for k, sg in ((1, 1), (2, -1)):
    a, b = (5, 6, 11, 12), (8, 9, 14, 15)
    if sg < 0: a, b = b, a
    POSES[f'trepar_{k}'] = {a[0]: (0, -0.12, 0.45), a[1]: (0, -0.16, 0.95), b[0]: (0, -0.12, 0.3), b[1]: (0, -0.16, 0.7),
                            a[2]: (0, -0.25, 0.3), a[3]: (0, -0.12, 0.3), b[2]: (0, -0.04, 0.0), b[3]: (0, 0.0, 0.0)}
if __name__ == '__main__':
    for n, p in POSES.items():
        json.dump({str(k): v for k, v in p.items()}, open('/tmp/pose.json', 'w'))
        subprocess.run(['python3', 'narrador3d.py', f'pose_{n}'], cwd='/home/claude/art3d', capture_output=True)
        print(n, flush=True)
