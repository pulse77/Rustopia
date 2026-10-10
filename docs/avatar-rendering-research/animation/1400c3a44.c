
void FUN_1400c3a44(longlong param_1)

{
  byte bVar1;
  undefined1 uVar2;
  undefined8 uVar3;
  undefined8 uVar4;
  float fVar5;
  
  if ((10.0 < ABS(*(float *)(param_1 + 0x1238))) || (10.0 < ABS(*(float *)(param_1 + 0x123c)))) {
    FUN_1400c4fb4();
  }
  else {
    *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) + *(float *)(param_1 + 0x1314);
    DAT_14040a878 = DAT_14040a878 + 3.0;
    *(undefined1 *)(param_1 + 0x12d0) = 0xb;
    DAT_14040a874 = DAT_14040a874 + 1;
    bVar1 = *(byte *)(param_1 + 0x12d1);
    if (bVar1 < 0x80) {
      fVar5 = (float)bVar1 + 180.0;
    }
    else {
      fVar5 = 180.0 - (float)(int)(bVar1 - 0x80);
    }
    FUN_14008bba4(param_1 + 0x12c4,fVar5,*(float *)(param_1 + 0x1314) * 900.0);
    FUN_14008bba4(param_1 + 0x12c8,360.0 - fVar5,*(float *)(param_1 + 0x1314) * 900.0);
    fVar5 = *(float *)(param_1 + 0x12d8) + *(float *)(param_1 + 0x1314);
    *(float *)(param_1 + 0x12d8) = fVar5;
    if (0.06 < fVar5) {
      *(float *)(param_1 + 0x12d8) = fVar5 - 0.06;
      DAT_14040a874 = DAT_14040a874 + 0x62;
      if (*(byte *)(param_1 + 0x12d1) < 0x80) {
        uVar4 = 0x94;
        uVar3 = 0x80;
      }
      else {
        uVar4 = 0x14;
        uVar3 = 0;
      }
      uVar2 = FUN_14008c444(uVar3,uVar4);
      *(undefined1 *)(param_1 + 0x12d1) = uVar2;
    }
    FUN_14008e514(param_1 + 0x12b4,*(undefined4 *)(param_1 + 0x12b8),
                  *(undefined4 *)(param_1 + 0x1314));
    FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                  *(undefined4 *)(param_1 + 0x1314));
    if (3.0 <= *(float *)(param_1 + 0x129c)) {
      *(undefined4 *)(param_1 + 0x129c) = 0;
      *(undefined1 *)(param_1 + 0x1294) = 0;
    }
  }
  return;
}


