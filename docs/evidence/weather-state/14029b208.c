short FUN_14029b208(longlong param_1)

{
  short sVar1;
  
  sVar1 = *(short *)(param_1 + 0x90);
  if (sVar1 == 0) {
    sVar1 = *(short *)(param_1 + 0x8c);
  }
  return sVar1;
}
