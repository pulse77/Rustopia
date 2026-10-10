
void FUN_1400bfb88(longlong param_1)

{
  longlong lVar1;
  float fVar2;
  float fVar3;
  undefined4 uVar4;
  undefined4 local_res8;
  float local_resc;
  float local_res10;
  float local_res14;
  
  DAT_14040a874 = DAT_14040a874 + 0xd;
  fVar2 = *(float *)(param_1 + 0x1230);
  local_res8 = 0;
  local_resc = 0.0;
  FUN_1400aad10(fVar2,*(float *)(param_1 + 0x12fc) <= fVar2 && fVar2 != *(float *)(param_1 + 0x12fc)
                ,0);
  local_res10 = (float)((uint)*(byte *)(param_1 + 0x1265) * 0xe) +
                (*(float *)(param_1 + 0x1230) - 7.0);
  local_res14 = *(float *)(param_1 + 0x1234) - 14.0;
  if ((*(short *)(param_1 + 0x12) == 0x6f4) && ((*(byte *)(param_1 + 0x1226) & 1) == 0)) {
    local_res8 = *(undefined4 *)(param_1 + 0x12fc);
    local_resc = *(float *)(param_1 + 0x1300);
  }
  else {
    local_res8 = FUN_14008c478(*(float *)(param_1 + 0x12fc) - 16.0,
                               *(float *)(param_1 + 0x12fc) + 16.0);
    local_resc = (float)FUN_14008c478(*(float *)(param_1 + 0x1300) - 16.0,
                                      *(float *)(param_1 + 0x1300) + 16.0);
  }
  fVar2 = (float)FUN_1402d0ad8(local_resc - local_res14);
  DAT_14040a878 = DAT_14040a878 + 246139.0 + 207744.0;
  fVar2 = (fVar2 * 180.0) / 3.14159 - 90.0;
  if ((*(short *)(param_1 + 0x12) == 0x6f4) && ((*(byte *)(param_1 + 0x1226) & 1) == 0)) {
    if (*(char *)(param_1 + 0x1265) != '\0') {
      fVar2 = -fVar2;
    }
    fVar2 = fVar2 + 45.0;
  }
  for (; fVar2 < 0.0; fVar2 = fVar2 + 360.0) {
  }
  for (; 360.0 <= fVar2; fVar2 = fVar2 + -360.0) {
  }
  fVar3 = (float)FUN_14000ec0c(&local_res8,&local_res10);
  FUN_14008bba4(param_1 + 0x12c8);
  *(float *)(param_1 + 0x12c4) = fVar2;
  *(float *)(param_1 + 0x12a4) = fVar3 / 48.0;
  *(char *)(param_1 + 0x12d0) =
       (local_res14 < *(float *)(param_1 + 0x1300) || local_res14 == *(float *)(param_1 + 0x1300)) +
       '\x01';
  if (fVar3 / 48.0 < 0.01) {
    *(undefined4 *)(param_1 + 0x12a4) = 0x3c23d70a;
  }
  *(undefined4 *)(param_1 + 0x12a0) = 0x3f800000;
  if ((*(short *)(param_1 + 0x12) == 0x6f4) && ((*(byte *)(param_1 + 0x1226) & 1) == 0)) {
    *(undefined4 *)(param_1 + 0x12b8) = 0;
    *(undefined4 *)(param_1 + 0x12c0) = 0;
  }
  else {
    uVar4 = FUN_14008c478(0xc0000000);
    *(undefined4 *)(param_1 + 0x12b8) = uVar4;
    uVar4 = FUN_14008c478(0xc0000000);
    *(undefined4 *)(param_1 + 0x12c0) = uVar4;
  }
  FUN_14008e514(param_1 + 0x12b4);
  FUN_14008e514(param_1 + 0x12bc);
  DAT_14040a874 = DAT_14040a874 + 1;
  *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) + *(float *)(param_1 + 0x1314);
  DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
  if (0.2 < *(float *)(param_1 + 0x129c)) {
    *(undefined4 *)(param_1 + 0x129c) = 0x3e4ccccd;
  }
  fVar2 = *(float *)(param_1 + 0x129c);
  while (0.05 <= fVar2) {
    if (*(char *)(param_1 + 0x1266) == '\0') {
      DAT_14040a878 = DAT_14040a878 + 271149.0;
      if ((*(short *)(param_1 + 0x12) == 0x6f4) && ((*(byte *)(param_1 + 0x1226) & 1) == 0)) {
        lVar1 = FUN_1401b4b9c();
        FUN_14019a410(lVar1 + 200,0x58,*(undefined4 *)(param_1 + 0x12fc),
                      *(undefined4 *)(param_1 + 0x1300),0,0x3f800000,0,0);
        *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) - 0.05;
      }
      else {
        lVar1 = FUN_1401b4b9c();
        FUN_14019a410(lVar1 + 200,1,local_res8,local_resc,0,0x3f800000,0,0);
      }
    }
    fVar2 = *(float *)(param_1 + 0x129c) - 0.05;
    *(float *)(param_1 + 0x129c) = fVar2;
  }
  fVar2 = *(float *)(param_1 + 0x1314) + *(float *)(param_1 + 0x12d8);
  *(float *)(param_1 + 0x12d8) = fVar2;
  if (0.5 < fVar2) {
    *(undefined1 *)(param_1 + 0x1294) = 0;
  }
  return;
}


