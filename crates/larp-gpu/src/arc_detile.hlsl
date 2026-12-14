// Reorder texels or compressed blocks into compact rows, keeping their bits intact.
cbuffer LayoutConstants : register(b0) {
    uint width;
    uint height;
    uint elementBytes;
    uint tilesPerRow;
    uint tileWidthShift;
    uint tileHeightShift;
    uint xShifts;
    uint yShifts;
};
ByteAddressBuffer tiled : register(t0);
RWByteAddressBuffer linearRows : register(u0);

uint spread(uint coordinate, uint shifts) {
    uint result = 0;
    while (coordinate != 0) {
        result |= (coordinate & 1u) << (shifts & 15u);
        coordinate >>= 1;
        shifts >>= 4;
    }
    return result;
}

[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    if (id.x >= width || id.y >= height)
        return;

    uint tile = (id.y >> tileHeightShift) * tilesPerRow + (id.x >> tileWidthShift);
    uint tileBase = (tile << (tileWidthShift + tileHeightShift)) * elementBytes;
    uint inX = id.x & ((1u << tileWidthShift) - 1u);
    uint inY = id.y & ((1u << tileHeightShift) - 1u);
    uint source = tileBase + spread(inX, xShifts) + spread(inY, yShifts);
    uint target = (id.y * width + id.x) * elementBytes;
    if (elementBytes == 4)
        linearRows.Store(target, tiled.Load(source));
    else if (elementBytes == 8)
        linearRows.Store2(target, tiled.Load2(source));
    else
        linearRows.Store4(target, tiled.Load4(source));
}
