import math


class Body:
    __slots__ = ("x", "y", "z", "vx", "vy", "vz", "m")

    def __init__(self, x, y, z, vx, vy, vz, m):
        self.x, self.y, self.z, self.vx, self.vy, self.vz, self.m = x, y, z, vx, vy, vz, m


def energy(b):
    e = 0.0
    for i in range(len(b)):
        e += 0.5 * b[i].m * (b[i].vx * b[i].vx + b[i].vy * b[i].vy + b[i].vz * b[i].vz)
        for j in range(i + 1, len(b)):
            dx = b[i].x - b[j].x
            dy = b[i].y - b[j].y
            dz = b[i].z - b[j].z
            e -= b[i].m * b[j].m / math.sqrt(dx * dx + dy * dy + dz * dz)
    return e


def advance(b, dt):
    n = len(b)
    for i in range(n):
        bi = b[i]
        for j in range(i + 1, n):
            bj = b[j]
            dx = bi.x - bj.x
            dy = bi.y - bj.y
            dz = bi.z - bj.z
            d2 = dx * dx + dy * dy + dz * dz
            mag = dt / (d2 * math.sqrt(d2))
            mi = bi.m * mag
            mj = bj.m * mag
            bi.vx -= dx * mj
            bi.vy -= dy * mj
            bi.vz -= dz * mj
            bj.vx += dx * mi
            bj.vy += dy * mi
            bj.vz += dz * mi
    for k in b:
        k.x += dt * k.vx
        k.y += dt * k.vy
        k.z += dt * k.vz


pi = 3.141592653589793
solar = 4.0 * pi * pi
dpy = 365.24
b = [
    Body(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, solar),
    Body(4.84143144246472090, -1.16032004402742839, -0.103622044471123109, 0.00166007664274403694 * dpy, 0.00769901118419740425 * dpy, -0.0000690460016972063023 * dpy, 0.000954791938424326609 * solar),
    Body(8.34336671824457987, 4.12479856412430479, -0.403523417114321381, -0.00276742510726862411 * dpy, 0.00499852801234917238 * dpy, 0.0000230417297573763929 * dpy, 0.000285885980666130812 * solar),
    Body(12.8943695621391310, -15.1111514016986312, -0.223307578892655734, 0.00296460137564761618 * dpy, 0.00237847173959480950 * dpy, -0.0000296589568540237556 * dpy, 0.0000436624404335156298 * solar),
    Body(15.3796971148509165, -25.9193146099879641, 0.179258772950371181, 0.00268067772490389322 * dpy, 0.00162824170038242295 * dpy, -0.0000951592254519715870 * dpy, 0.0000515138902046611451 * solar),
]
px = py = pz = 0.0
for x in b:
    px += x.vx * x.m
    py += x.vy * x.m
    pz += x.vz * x.m
b[0].vx = 0.0 - px / solar
b[0].vy = 0.0 - py / solar
b[0].vz = 0.0 - pz / solar
print(f"{energy(b):.9f}")
for _ in range(5000000):
    advance(b, 0.01)
print(f"{energy(b):.9f}")
