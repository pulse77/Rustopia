
ulonglong FUN_140c714a0(longlong param_1)

{
  uint uVar1;
  
  uVar1 = *(uint *)(param_1 + 0x60);
  if (uVar1 == 4) {
    return (ulonglong)(~(*(byte *)(param_1 + 0x52) >> 6) & 1);
  }
  if (uVar1 == 9) {
    return (ulonglong)(*(byte *)(param_1 + 0x52) >> 6 & 1);
  }
  if ((uVar1 < 0xe) && ((0x3decU >> (uVar1 & 0x1f) & 1) != 0)) {
    return (ulonglong)(uint3)(uVar1 >> 8) << 8;
  }
  return (ulonglong)*(byte *)(param_1 + 0x5c);
}


