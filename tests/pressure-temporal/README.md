# Temporal pressure workgroup feasibility (isolated)

The v228 WebGL solver still performs 25 half-rounded iterations over a dense active domain. This is a different feasibility route from fragment-shader fusion: a compute workgroup holds two packed pressure arrays and a divergence array, repeats five steps with workgroup barriers, then writes only its core. No app import and no artifact changes. One writer per packed word; both half lanes re-round before feeding the next step. There is no optional shader-f16 feature requirement.

The host oracle compares full-domain half-word roundtrips against dependency cones at every group boundary: 2808 checkpoints, including thin/tail domains, clamped edges, dense inputs and small alternating values. Broken zero walls and delayed rounding must fail. The explicit 16-square WGSL core reads a 28×26 region (six horizontal halo cells to keep each word owned by one thread). The clipped geometric model for a symmetric 5-cell dependency cone estimates about 56.6% (300) and 58.7% (450) more cell arithmetic than 25 passes with no halo, not a performance estimate. The actual packed allocation is 4368 shared bytes/group; shader padding and control flow add further work.

Software runner checks test the isolated kernel against the host oracle including every group of five at 300×300 / 450×450. They are neither WebGL driver bit-parity nor a browser/real-hardware speed result. The current cloud browser had no fallback WebGPU adapter. A useful next gate requires true browser adapter support and data staying on the same physical GPU; a CPU bridge between WebGL and compute for each step would defeat the purpose. No pretense that this replaces the full wind pipeline or qualifies for release. Keep the current WebGL path intact.

## Interior specialization

An aligned full halo does not need four coordinate clamps before each
neighbor lookup. It can load the existing half-word pairs directly and
use local coordinates in all five substeps. The boundary path is
unchanged, including odd tails, clamp semantics, and half-rounding at
each step. At 300 or 450, over 80% of dispatched groups have a full halo.
This count is not a speed estimate. Before integrating into a resident
wind pipeline, verify the same checksums on Intel hardware and measure
paired GPU intervals on the original and specialized kernels, with
identical buffers and without transfers inside either measured interval.
