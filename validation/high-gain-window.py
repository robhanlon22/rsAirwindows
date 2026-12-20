"""Reproduce the Edge and Creature window with Python 3 and NumPy.

Times use the 44.1 kHz design grid. The frequency variable is in cycles
per design sample. The deployed constants in resample/parallel.rs are
normative because different BLAS and FFT builds can round differently.
The plug-ins and the test suite do not depend on Python.
"""

import numpy as np

R = 28
L = 64
M = 8192
t = np.arange(R * L + 1) / L
N = 14
f = np.arange(2 * M + 1) / M
cut = 19650 / 44100
phase = np.pi * t / R

# Use the even extension of a 64x oversampled cardinal sinc.
A0 = np.cos(np.outer(phase, np.arange(N))) * np.sinc(t[:, None]) / L
A0[1:] *= 2
dB = lambda x: 20 * np.log10(np.maximum(np.abs(x), 1e-16))

# Small-signal Creature recurrence at full drive and depth. Weight each
# image by the gain of all 33 stages. The second weight is the skirt of
# the fourteen-pole filter at a 17 kHz Edge setting.
B = 0.5 / abs(1.0 - 0.75 * np.exp(2j * np.pi * f))
boost = 33 * dB(B)
ratio = np.abs(np.tan(np.pi * f)) / np.tan(np.pi * 17000 / 44100)
E = np.where((f > 0.5) & (f < 1), 1 / np.sqrt(1 + np.minimum(ratio, 200.0) ** 28), 1.0)


def bases(p):
    basis = A0 * np.cos(phase[:, None] / 2) ** p
    H = np.stack([np.fft.rfft(b, n=L * M).real[: 2 * M + 1] for b in basis.T], axis=1)
    response = np.cos(2 * np.pi * cut * t) @ basis
    return H, response


def fit(H, response, n=14, anchor=-0.02, creature=84, edge=115, passdb=48):
    H = H[:, :n]
    # Constrain the center to unity and 19.65 kHz to the target attenuation
    # after DC normalization. Optimize only in the remaining null space.
    A = np.array([np.ones(n), response[:n] - 10 ** (anchor / 20) * H[0]])
    q = np.linalg.lstsq(A, [1.0, 0.0], rcond=None)[0]
    U = np.linalg.svd(A)[2][2:].T
    # Relative error penalties in dB for the two stopbands and passband.
    W = np.maximum(np.power(10.0, (boost + creature) / 20), 10.0 ** (edge / 20) * E)
    W = np.minimum(W, 1e14)
    W[f < 0.55] = 0.0
    W[f < 0.446] = 10 ** (passdb / 20)
    W[f < 0.40] *= 4.0
    W[f < 0.35] *= 2.0
    k = np.r_[
        np.arange(0, round(0.46 * M), 8),
        np.arange(round(0.55 * M), round(0.75 * M), 3),
        np.arange(round(0.75 * M), round(1.2 * M), 5),
        np.arange(round(1.2 * M), round(1.99 * M), 24),
    ]
    Y = (H[k] - ((f[k] < 0.5)[:, None]) * H[0]) * W[k, None]
    D, z = Y @ U, -Y @ q
    weight, peak = np.ones_like(z), np.inf
    # Lawson iteration for the weighted peak error.
    for _ in range(18):
        x = np.linalg.lstsq(weight[:, None] * D, weight * z, rcond=None)[0]
        err = abs(D @ x - z)
        if err.max() < peak:
            peak, c = err.max(), q + U @ x
        weight *= np.maximum(err / err.max(), 1e-4) ** 0.33
        weight /= weight.max()
    v = H @ c
    amp = dB(v / v[0])
    worst = max((amp + boost)[f >= 0.55])
    edgepeak = max((amp + dB(E))[f >= 0.55])
    rip = max(abs(amp[f <= cut]))
    rip18 = max(abs(amp[f <= 0.41]))
    roll = amp[round(20000 * M / 44100)]
    return [worst, edgepeak, rip, rip18, roll], c


if __name__ == "__main__":
    metrics, coefficients = fit(*bases(8))
    window = np.cos(phase / 2) ** 8 * np.polynomial.chebyshev.chebval(np.cos(phase), coefficients)
    assert abs(window[0] - 1) < 1e-12 and np.max(np.diff(window)) <= 1e-12
    print(
        "Creature and Edge weighted stops, worst ripple to 19.65 and 18 kHz, response at 20 kHz (dB)"
    )
    print(*metrics)
    print("Cosine coefficients in ascending order")
    for c in coefficients:
        print(f"{c:.17g}")
