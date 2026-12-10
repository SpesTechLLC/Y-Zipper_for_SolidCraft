# Roadmap

## Sweep preview

v0.5.0 places complete tooth triplets along a straight axis, circular arc, helix or tangent planar sketch chain. The generator transports the cross-section along the centerline, applies the requested twist, and develops three flat rails from the resulting station positions.

## TODO · Sweep geometry and fabrication

- Accept splines, 3D sketch curves and body edges as centerlines. Track sketch edits so an existing result can be regenerated from the same path.
- Adapt individual tooth profiles in tight bends and compare their engagement with the Grasshopper solver. Verify the minimum bend radius, twist rate and slider travel with physical prints.
- Compare the current chord-length development with recursive unfolding, and add staggered splits for rails that exceed the print bed.

## Further validation

- Solve the upstream Grasshopper graph in Rhino 8 for a dimension-by-dimension comparison. Print a small rail and slider set on the A1 to measure engagement, retention and repeated operation.
- Develop and verify the paper's positive-retention and branch joints.
- Run the same package suite on Linux and macOS.
