/* IsShortRootBlock(int) */

undefined8 IsShortRootBlock(int param_1)

{
  if (((0x3c < param_1 - 0x21b0U) ||
      ((1L << ((ulong)(param_1 - 0x21b0U) & 0x3f) & 0x1041041041041041U) == 0)) &&
     ((0x18 < param_1 - 0x21f2U || ((1 << (ulong)(param_1 - 0x21f2U & 0x1f) & 0x1041041U) == 0)))) {
    return 0;
  }
  return 1;
}
