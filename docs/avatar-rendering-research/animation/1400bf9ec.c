
void FUN_1400bf9ec(longlong param_1)

{
  byte bVar1;
  longlong lVar2;
  float fVar3;
  
  *(undefined1 *)(param_1 + 0x12d0) = 3;
  FUN_14008bba4(param_1 + 0x12c4,0x43340000,*(float *)(param_1 + 0x1314) * 600.0);
  FUN_14008bba4(param_1 + 0x12c8,0x43340000,*(float *)(param_1 + 0x1314) * 600.0);
  *(undefined4 *)(param_1 + 0x12b8) = 0x3f800000;
  *(undefined4 *)(param_1 + 0x12c0) = 0x3f800000;
  DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
  if (*(int *)(param_1 + 0x1298) == 0) {
    fVar3 = *(float *)(param_1 + 0x129c) - *(float *)(param_1 + 0x1314);
    *(float *)(param_1 + 0x129c) = fVar3;
    while (fVar3 <= 0.0) {
      *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) + 0.05;
      if (*(char *)(param_1 + 0x1266) == '\0') {
        bVar1 = *(byte *)(param_1 + 0x1265);
        fVar3 = *(float *)(param_1 + 0x133c);
        lVar2 = FUN_1401b4b9c();
        FUN_14019a410(lVar2 + 200,2,
                      (float)(int)((uint)bVar1 * -2 + 1) * fVar3 + *(float *)(param_1 + 0x1230),
                      (*(float *)(param_1 + 0x1234) - 14.0) + *(float *)(param_1 + 0x1340),0,
                      0x3f800000,0,0);
      }
      fVar3 = *(float *)(param_1 + 0x129c);
    }
  }
  if ((*(char *)(param_1 + 0x125f) != '\0') || (*(char *)(param_1 + 0x1261) != '\0')) {
    *(undefined1 *)(param_1 + 0x1294) = 0;
  }
  return;
}


