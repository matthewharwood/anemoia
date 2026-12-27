"""Fit the finger bones around turned glass with a padded signed distance
constraint. Run after exporting the clean bind with atelier.py hand.
Values here are in millimetres, with the origin at the glass centre."""

import json
import struct
from pathlib import Path

import numpy as np
from scipy.optimize import least_squares
from scipy.spatial.transform import Rotation as R

base = Path(__file__).resolve().parents[2]
raw = (base / "art/jar/rig/Hand.glb").read_bytes()
n = struct.unpack("<I", raw[12:16])[0]
doc = json.loads(raw[20 : 20 + n])


def data(k):
    a = doc["accessors"][doc["meshes"][0]["primitives"][0]["attributes"][k]]
    view = doc["bufferViews"][a["bufferView"]]
    kind = {5126: "f4", 5123: "u2", 5121: "u1"}[a["componentType"]]
    return np.frombuffer(
        raw,
        dtype=kind,
        offset=n + 28 + view.get("byteOffset", 0) + a.get("byteOffset", 0),
        count=a["count"] * int(a["type"][-1]),
    ).reshape(a["count"], -1)


pos = data("POSITION").astype(float) * 1000
weights = data("WEIGHTS_0")
joints = data("JOINTS_0")
bones = [doc["nodes"][i] for i in doc["skins"][0]["joints"]]
names = [j["name"] for j in bones]
bind = np.asarray([b.get("translation", [0] * 3) for b in bones]) * 1000
for i in range(len(bind)):
    if names[i] == "Sleeve" or i >= 3 and i % 3:
        bind[i] += bind[i - 1]
offsets = bind[3:].reshape(5, 3, 3)
tips = np.array([[-27, 170, -2], [-3, 181, -1], [22, 171, -4], [45, 141, -5], [-73, 106, -8]])
toes = np.concatenate([np.diff(offsets, axis=1), (tips - offsets[:, 2])[:, None]], axis=1)
initial = np.array([[18.0, -115.0, 57.0], [-0.424, 0.33, -0.88], [0.197, -0.82, -0.442]])
forward = initial[1] / np.linalg.norm(initial[1])
across = np.cross(forward, initial[2])
across /= np.linalg.norm(across)
rest = R.from_matrix(np.stack([across, forward, np.cross(across, forward)], axis=1))
phi = np.array(
    [
        [-0.33, -0.82, -0.391],
        [-0.44, -0.779, -0.346],
        [-0.53, -0.813, -0.397],
        [-0.53, -0.857, -0.411],
        [-0.84, -0.72, -0.483],
    ]
)
spread = np.array([0.0, 0.0, 0.04, 0.181, 0.28])
start = np.r_[initial[0], np.zeros(3), phi.flatten(), spread, -0.17, -0.06, -0.23, -0.18]
limits = np.array(
    [
        [0, -145, 19, -0.61, -0.6, -0.6]
        + [-1.57, -1.62, -1.2] * 5
        + [-0.27, -0.24, -0.16, -0.11, -0.49]
        + [-1.25, -0.56, -0.75, -0.57],
        [64, -71, 113, 0.61, 0.61, 0.61]
        + [0.21, 0.02, 0.031] * 5
        + [0.272, 0.25, 0.364, 0.48, 0.85]
        + [0.62, 0.51, 0.68, 0.5],
    ]
)
weights_prior = np.array(
    [19, 15, 20, 0.256, 0.256, 0.256]
    + [0.62, 0.47, 0.43] * 5
    + [0.18, 0.165, 0.18, 0.22, 0.47, 0.55, 0.33, 0.49, 0.38]
)
targets = np.array([[33, -35, -43], [5, -18, -54], [-25, -23, -49], [-47, -43, -29], [54, -23, 8]])


def solve(a):
    wrist = a[:3]
    rot = (rest * R.from_rotvec(a[3:6])).as_matrix()
    angles = np.zeros((5, 3, 3))
    angles[:, :, 0] = a[6:21].reshape(5, 3)
    angles[:, 0, 2] = a[21:26]
    angles[4, :2, 1] = a[26:28]
    angles[4, 1:, 2] = a[28:30]
    spin = R.from_euler("xyz", angles.reshape(15, 3)).as_matrix().reshape((5, 3, 3, 3))
    turn = np.empty_like(spin)
    loc = np.empty((5, 4, 3))
    loc[:, 0] = wrist + offsets[:, 0] @ rot.T
    for j in range(3):
        turn[:, j] = (rot if j == 0 else turn[:, j - 1]) @ spin[:, j]
        loc[:, j + 1] = loc[:, j] + (turn[:, j] @ toes[:, j, :, None])[:, :, 0]
    return wrist, rot, angles, turn, loc


def gap(q):
    # Signed distance to a glass cylinder with a 6 mm bevel
    rr = np.linalg.norm(q[..., [0, 2]], axis=-1) - 42
    d = -71 - q[..., 1]
    return np.hypot(np.maximum(0.0, rr), np.maximum(0.0, d)) + np.minimum(0.0, np.maximum(rr, d)) - 6.0


def surface(a, idx):
    wrist, rot, _angles, turn, loc = solve(a)
    tf = np.concatenate((np.stack([rot] * 3), turn.reshape(-1, 3, 3)))
    tr = np.concatenate((bind[:3] @ rot.T + wrist, loc[:, :3].reshape(-1, 3)))
    j = joints[idx]
    src = pos[idx, None, :] - bind[j]
    skin = (tf[j] @ src[..., None])[..., 0] + tr[j]
    return (weights[idx, :, None] * skin).sum(axis=1)


subset = np.array([], int)
# Recompute the closest points on the five distal pads after each solve.
# Keep the palm off the glass while selecting for gentle fingertip contact.
pads = []
groups = (joints[np.arange(len(pos)), weights.argmax(axis=1)].astype(int) - 3) // 3


def fun(a):
    _wrist, _rot, _angles, _turn, loc = solve(a)
    line = np.concatenate((loc, (loc[:, 1:] + loc[:, :-1]) * 0.5), axis=1)
    pad = np.array([[11, 9, 8.5, 7, 10, 9, 7.5]] * 5)
    pad[3] *= 0.81
    pad[4] *= 1.14
    comfort = np.minimum(gap(line) - pad, 0.0) * 0.634
    contact = (gap(loc[:, 2:]) - pad[:, 2:4]) * 0.667
    separation = np.linalg.norm(loc[:-2, 1:] - loc[1:4, 1:], axis=2)
    collide = np.minimum(separation - 16.75, 0.0) * 1.41
    prior = (a - start) / weights_prior
    accuracy = (loc[:, -1] - targets) / np.array([3.5, 4.6, 3.7])
    pressure = gap(surface(a, subset)) if len(subset) else np.empty(0)
    shell = np.minimum(pressure - 0.19, 0.0) * 3.2
    touch = (pressure[pads] - 0.13) * 1.95
    return np.r_[
        comfort.ravel(), contact.ravel(), collide.ravel(), prior, accuracy.ravel(), shell, touch
    ]


a = start
for i in range(8):
    ans = least_squares(fun, a, bounds=limits, x_scale="jac", max_nfev=75, ftol=0.0001)
    a = ans.x
    gap_all = gap(surface(a, np.arange(pos.shape[0])))
    print(
        f"{i}   cost {ans.cost:.1f}   max penetration {max(0.0, -gap_all.min()):.2f}   "
        f"penetrated vertices {(gap_all < 0).sum()}"
    )
    pts = surface(a, np.arange(len(pos)))
    closest = []
    for j in range(5):
        k = np.flatnonzero(groups == j)
        tip = k[pts[k, 1] > pts[k, 1].max() - 16]
        closest.append(tip[gap_all[tip].argmin()])
    subset = np.unique(np.r_[subset, np.argsort(gap_all)[:89], closest])
    pads = np.searchsorted(subset, closest).tolist()
if gap_all.min() < 0 or max(gap_all[closest]) > 1.5:
    raise RuntimeError("Glass contact fit failed")
wrist, rot, angles, turn, loc = solve(a)
print("Wrist", wrist.round(2), "\nContacts", np.round(loc, 1))
posture = {
    "translation": (wrist * 0.001).round(7).tolist(),
    "rotation": R.from_matrix(rot).as_quat().round(8).tolist(),
    "grip": dict(zip(names[3:], angles.reshape(-1, 3).round(7).tolist())),
}
(base / "assets/encounters/first-catch/grip.json").write_text(json.dumps(posture, indent=2) + "\n")
