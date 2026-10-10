
void FUN_1400c0770(longlong param_1)

{
  float fVar1;
  float fVar2;
  
  *(undefined4 *)(param_1 + 0x12b8) = 0;
  *(undefined4 *)(param_1 + 0x12c0) = 0;
  FUN_14008e514(param_1 + 0x12b4,0,*(float *)(param_1 + 0x1314) * 30.0);
  FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                *(float *)(param_1 + 0x1314) * 30.0);
  *(undefined1 *)(param_1 + 0x12d0) = 2;
  if (*(short *)(param_1 + 0x1a) == 0xb4a) {
    FUN_14008bba4(param_1 + 0x12c4,0x43a78000,*(float *)(param_1 + 0x1314) * 600.0);
    fVar2 = *(float *)(param_1 + 0x1314);
    fVar1 = (float)FUN_14009045c(400);
    FUN_14008bba4(param_1 + 0x12c8,fVar1 * 10.0 + 270.0,fVar2 * 900.0);
  }
  else if (*(short *)(param_1 + 0x1a) == 0x10b6) {
    FUN_14008bba4(param_1 + 0x12c4,0x43a78000,*(float *)(param_1 + 0x1314) * 600.0);
    fVar2 = *(float *)(param_1 + 0x1314);
    fVar1 = (float)FUN_14009045c(800);
    FUN_14008bba4(param_1 + 0x12c8,fVar1 * 10.0 + 270.0,fVar2 * 900.0);
    if (DAT_14040a878 < 175.95) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
  }
  else {
    fVar1 = ((ABS(*(float *)(param_1 + 0x1238)) * 800.0) / *(float *)(param_1 + 0x135c) + 400.0) *
            *(float *)(param_1 + 0x1314);
    fVar2 = 6000.0;
    if (fVar1 <= 6000.0) {
      fVar2 = fVar1;
    }
    fVar1 = -6000.0;
    if (-6000.0 <= fVar2) {
      fVar1 = fVar2;
    }
    fVar2 = *(float *)(param_1 + 0x12c8) - fVar1;
    fVar1 = fVar1 + *(float *)(param_1 + 0x12c4);
    *(float *)(param_1 + 0x12c8) = fVar2;
    *(float *)(param_1 + 0x12c4) = fVar1;
    if (360.0 <= fVar1) {
      do {
        fVar1 = fVar1 + -360.0;
      } while (360.0 <= fVar1);
      *(float *)(param_1 + 0x12c4) = fVar1;
    }
    if (fVar2 < 0.0) {
      do {
        fVar2 = fVar2 + 360.0;
      } while (fVar2 < 0.0);
      *(float *)(param_1 + 0x12c8) = fVar2;
    }
  }
  return;
}


