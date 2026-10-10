
void FUN_1400c0fd4(longlong param_1)

{
  float fVar1;
  
  fVar1 = *(float *)(param_1 + 0x1314) + *(float *)(param_1 + 0x129c);
  *(float *)(param_1 + 0x129c) = fVar1;
  if (fVar1 <= 2.0) {
    *(undefined1 *)(param_1 + 0x12d0) = 8;
    FUN_14008bba4(param_1 + 0x12c4,0,*(float *)(param_1 + 0x1314) * 180.0);
    if (*(char *)(param_1 + 0x12d1) == '\0') {
      FUN_14008bba4((float *)(param_1 + 0x12c8),0x43610000,*(float *)(param_1 + 0x1314) * 720.0);
      DAT_14040a874 = DAT_14040a874 + 0x3b;
      fVar1 = *(float *)(param_1 + 0x12c8);
      if ((224.0 <= fVar1) && (fVar1 <= 226.0)) {
        *(undefined1 *)(param_1 + 0x12d1) = 1;
      }
    }
    else if (*(char *)(param_1 + 0x12d1) == '\x01') {
      FUN_14008bba4((float *)(param_1 + 0x12c8),0x43070000,*(float *)(param_1 + 0x1314) * 720.0);
      fVar1 = *(float *)(param_1 + 0x12c8);
      if ((134.0 <= fVar1) && (fVar1 <= 136.0)) {
        *(undefined1 *)(param_1 + 0x12d1) = 0;
      }
    }
  }
  else {
    *(undefined1 *)(param_1 + 0x1294) = 0;
  }
  return;
}


