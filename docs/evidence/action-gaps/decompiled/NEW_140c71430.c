
byte FUN_140c71430(longlong param_1)

{
  if (*(int *)(param_1 + 0x60) == 4) {
    return ~(*(byte *)(param_1 + 0x52) >> 6) & 1;
  }
  if (*(int *)(param_1 + 0x60) == 9) {
    return *(byte *)(param_1 + 0x52) >> 6 & 1;
  }
  return *(byte *)(param_1 + 0x5c);
}


