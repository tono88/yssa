"""Poses de juego del narrador de perfil (#69): reposo, caminar (4), saltar, trepar por cuerda (2).
Desplazamientos en metros por nodo del esqueleto de narrador3d (adelante = -y)."""
import json, math, subprocess, sys
sys.path.insert(0, '/home/claude/art3d')
POSES = {}
POSES['reposo'] = {}
for k in range(4):
    s = math.sin(k * math.pi / 2); c = math.cos(k * math.pi / 2)
    li, ld = 0.1 * max(0, c), 0.1 * max(0, -c)      # la pierna que pasa por delante se levanta
    POSES[f'caminar_{k + 1}'] = {
        11: (0, -0.12 * s - 0.08 * li / 0.1 if li else -0.12 * s, 0.03 * max(0, s) + li), 12: (0, -0.26 * s + 0.1 * li / 0.1 if li else -0.26 * s, 0.07 * max(0, -s) + li * 1.3),
        14: (0, 0.12 * s - 0.08 * ld / 0.1 if ld else 0.12 * s, 0.03 * max(0, -s) + ld), 15: (0, 0.26 * s + 0.1 * ld / 0.1 if ld else 0.26 * s, 0.07 * max(0, s) + ld * 1.3),
        5: (0, 0.07 * s, 0), 6: (0, 0.17 * s, 0.03 * abs(s)), 8: (0, -0.07 * s, 0), 9: (0, -0.17 * s, 0.03 * abs(s)),
        0: (0, 0, 0.015 * abs(s)), 1: (0, 0, 0.015 * abs(s))}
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
