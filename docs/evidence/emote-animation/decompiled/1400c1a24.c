void FUN_1400c1a24(longlong param_1,undefined8 param_2)
{
  float fVar1;
  byte bVar2;
  undefined1 uVar3;
  int iVar4;
  longlong lVar5;
  float fVar6;
  float fVar7;
  *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) + *(float *)(param_1 + 0x1314);
  DAT_14040a878 = DAT_14040a878 + 157518.0;
  *(byte *)(param_1 + 0x12d0) = (*(byte *)(param_1 + 0x12d1) & 1) + 0x1a;
  FUN_14008bba4(param_1 + 0x12c4,param_2,*(float *)(param_1 + 0x1314) * 600.0);
  if (*(char *)(param_1 + 0x12d2) == '\0') {
    fVar6 = 315.0;
  }
  else {
    fVar6 = 345.0;
  }
  FUN_14008bba4((float *)(param_1 + 0x12c8));
  FUN_14008e514((float *)(param_1 + 0x12b4));
  FUN_14008e514((float *)(param_1 + 0x12bc));
  fVar7 = *(float *)(param_1 + 0x12c8);
  if ((fVar6 - 1.0 <= fVar7) && (fVar7 <= fVar6 + 1.0)) {
    *(char *)(param_1 + 0x12d2) = '\x01' - *(char *)(param_1 + 0x12d2);
  }
  fVar6 = *(float *)(param_1 + 0x12b4);
  if (fVar6 == *(float *)(param_1 + 0x12b8)) {
    if (*(float *)(param_1 + 0x12b8) == -2.0) {
      *(undefined4 *)(param_1 + 0x12b8) = 0x3f800000;
    }
    else {
      *(undefined4 *)(param_1 + 0x12b8) = 0xc0000000;
    }
  }
  *(undefined4 *)(param_1 + 0x12c0) = *(undefined4 *)(param_1 + 0x12b8);
  *(float *)(param_1 + 0x12bc) = fVar6;
  if (1.0 <= *(float *)(param_1 + 0x129c)) {
    *(char *)(param_1 + 0x12d1) = *(char *)(param_1 + 0x12d1) + '\x01';
    uVar3 = *(undefined1 *)(param_1 + 0x12d1);
    if (3 < *(byte *)(param_1 + 0x12d1)) {
      uVar3 = 0;
    }
    *(undefined1 *)(param_1 + 0x12d1) = uVar3;
    *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) - 1.0;
    iVar4 = FUN_1402d3d58();
    if (iVar4 % 100 == 0x2b) {
      DAT_14040a878 = DAT_14040a878 + (float)(int)DAT_14040a870;
    }
    bVar2 = *(byte *)(param_1 + 0x1265);
    fVar6 = *(float *)(param_1 + 0x1234);
    if (bVar2 == 0) {
      fVar7 = *(float *)(param_1 + 0x1230) + 8.0;
    }
    else {
      fVar7 = *(float *)(param_1 + 0x1230) + -8.0;
    }
    if (*(char *)(param_1 + 0x1266) == '\0') {
      fVar1 = *(float *)(param_1 + 0x133c);
      lVar5 = FUN_1401b4b9c();
      FUN_14019a410(lVar5 + 200,0x16,(float)(int)((uint)bVar2 * -2 + 1) * fVar1 + fVar7,
                    (fVar6 - 23.0) + *(float *)(param_1 + 0x1340),(float)*(byte *)(param_1 + 0x1265)
                    ,0,0,0);
    }
  }
  return;
}
