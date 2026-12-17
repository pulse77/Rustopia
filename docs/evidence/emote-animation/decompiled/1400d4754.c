void FUN_1400d4754(longlong param_1,char param_2,char param_3)
{
  float fVar1;
  if (param_2 != '\0') {
    fVar1 = *(float *)(param_1 + 0x1314) + *(float *)(param_1 + 0x16e8);
    *(float *)(param_1 + 0x16e8) = fVar1;
    if (((param_3 != '\0') && (3.0 < fVar1)) && (*(char *)(param_1 + 0x16ec) == '\0')) {
      *(undefined1 *)(param_1 + 0x16ec) = 1;
      FUN_1400b8174();
    }
  }
  return;
}
