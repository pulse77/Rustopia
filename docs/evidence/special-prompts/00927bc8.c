/* IsBountifulSeed(int) */

undefined8 IsBountifulSeed(int param_1)

{
  if (((0x3c < param_1 - 0x21afU) ||
      ((1L << ((ulong)(param_1 - 0x21afU) & 0x3f) & 0x1041041041041041U) == 0)) &&
     ((0x18 < param_1 - 0x21f1U || ((1 << (ulong)(param_1 - 0x21f1U & 0x1f) & 0x1041041U) == 0)))) {
    return 0;
  }
  return 1;
}
