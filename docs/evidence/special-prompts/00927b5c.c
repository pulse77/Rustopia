/* IsMatureRootBlock(int) */

undefined8 IsMatureRootBlock(int param_1)

{
  if (((0x3c < param_1 - 0x21b2U) ||
      ((1L << ((ulong)(param_1 - 0x21b2U) & 0x3f) & 0x1041041041041041U) == 0)) &&
     ((0x18 < param_1 - 0x21f4U || ((1 << (ulong)(param_1 - 0x21f4U & 0x1f) & 0x1041041U) == 0)))) {
    return 0;
  }
  return 1;
}
