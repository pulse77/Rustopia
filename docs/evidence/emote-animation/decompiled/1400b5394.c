void FUN_1400b5394(longlong param_1)
{
  float fVar1;
  float fVar2;
  short sVar3;
  char cVar4;
  undefined4 uVar5;
  undefined8 uVar6;
  longlong lVar7;
  longlong lVar8;
  float fVar9;
  float fVar10;
  undefined4 local_68;
  undefined4 local_64;
  cVar4 = FUN_1400d5f0c(param_1,1);
  if (((cVar4 != '\0') || (*(char *)(param_1 + 0x1294) == '\a')) ||
     ((byte)(*(char *)(param_1 + 0x1294) - 0xcU) < 2)) {
    *(undefined1 *)(param_1 + 0x1294) = 0;
  }
  uVar6 = FUN_1400a2050();
  uVar5 = FUN_1400077d8(uVar6);
  *(undefined4 *)(param_1 + 0x16b0) = uVar5;
  lVar8 = 2;
  *(undefined1 *)(param_1 + 0x15e0) = 2;
  if (((*(short *)(param_1 + 0x1c) == 0xa52) && (*(char *)(param_1 + 0x1266) == '\0')) &&
     ((*(longlong *)(param_1 + 0x15d0) != 0 && (*(char *)(param_1 + 0x125e) == '\0')))) {
    uVar5 = *(undefined4 *)(*(longlong *)(param_1 + 0x15d0) + 0x48);
    lVar7 = FUN_1401b4b9c();
    FUN_14019a410(lVar7 + 200,0x6f,0,0,0,0,0,uVar5);
  }
  if (((*(short *)(param_1 + 0x1c) == 0x48e) || (*(short *)(param_1 + 0x1c) == 0xc28)) &&
     ((*(char *)(param_1 + 0x125e) == '\0' && (*(char *)(param_1 + 0x1266) == '\0')))) {
    lVar7 = FUN_1401b4b9c();
    sVar3 = *(short *)(param_1 + 0x1c);
    uVar5 = FUN_14008c478(0x43070000,0x43ca8000);
    FUN_14019a410(lVar7 + 200,0x33,*(undefined4 *)(param_1 + 0x1230),
                  *(undefined4 *)(param_1 + 0x1234),uVar5,(float)(sVar3 == 0xc28),0,0);
  }
  if (*(short *)(param_1 + 0x1c) == 0x11b6) {
    lVar7 = FUN_1401b4b9c();
    FUN_14019a410(lVar7 + 200,0x6d,*(float *)(param_1 + 0x1230) - 20.0,
                  *(float *)(param_1 + 0x1234) - 10.0,0x43070000,0x42000000,0,0);
    lVar7 = FUN_1401b4b9c();
    FUN_14019a410(lVar7 + 200,0x6d,*(float *)(param_1 + 0x1230) + 20.0,
                  *(float *)(param_1 + 0x1234) - 10.0,0x42340000,0x42000000,0,0);
  }
  if ((((*(short *)(param_1 + 0x1c) == 0x6ca) && (*(char *)(param_1 + 0x1261) == '\0')) &&
      (*(char *)(param_1 + 0x125e) == '\0')) &&
     ((*(char *)(param_1 + 0x1266) == '\0' && (*(longlong *)(param_1 + 0x15d0) != 0)))) {
    lVar7 = FUN_1401b4b9c();
    FUN_14019a410(lVar7 + 200,0x4f,*(undefined4 *)(param_1 + 0x1230),
                  *(undefined4 *)(param_1 + 0x1234),0,0,0,0);
  }
  if (((*(short *)(param_1 + 0x1c) == 0x720) && (*(char *)(param_1 + 0x1261) == '\0')) &&
     ((*(char *)(param_1 + 0x125e) == '\0' &&
      ((*(char *)(param_1 + 0x1266) == '\0' && (*(longlong *)(param_1 + 0x15d0) != 0)))))) {
    do {
      lVar7 = FUN_1400a6e18();
      fVar10 = *(float *)(lVar7 + 0x1320);
      fVar9 = (float)FUN_14008c478(0,0x3f800000);
      if (fVar9 < fVar10) {
        fVar10 = *(float *)(param_1 + 0x1248);
        fVar9 = *(float *)(param_1 + 0x1248);
        fVar1 = *(float *)(param_1 + 0x1240);
        fVar2 = *(float *)(param_1 + 0x1240);
        lVar7 = FUN_1401b4b9c();
        fVar10 = (float)FUN_14008c478((fVar9 - fVar2) * -0.5,(fVar10 - fVar1) * 0.5);
        FUN_14019a410(lVar7 + 200,0x5b,fVar10 + *(float *)(param_1 + 0x1230),
                      *(undefined4 *)(param_1 + 0x1234),0,0x40400000,0,0);
      }
      lVar8 = lVar8 + -1;
    } while (lVar8 != 0);
    *(undefined4 *)(param_1 + 0x1318) = 0x3f000000;
  }
  if (*(short *)(param_1 + 0x16) == 0x794) {
    lVar8 = FUN_1401b4b9c();
    FUN_14019a410(lVar8 + 200,0x65,*(float *)(param_1 + 0x1230) - 8.0,
                  *(undefined4 *)(param_1 + 0x1234),0x42b40000,0,0,0);
    lVar8 = FUN_1401b4b9c();
    FUN_14019a410(lVar8 + 200,0x65,*(float *)(param_1 + 0x1230) + 8.0,
                  *(undefined4 *)(param_1 + 0x1234),0x42b40000,0,0,0);
  }
  if (*(short *)(param_1 + 0x16) == 0xa0e) {
    lVar8 = FUN_1401b4b9c();
    FUN_14019a410(lVar8 + 200,0x13,*(undefined4 *)(param_1 + 0x1230),
                  *(undefined4 *)(param_1 + 0x1234),0x42b40000,0x3f800000,0,0);
  }
  if (*(short *)(param_1 + 0x1c) == 0x139c) {
    local_68 = *(undefined4 *)(param_1 + 0x1230);
    local_64 = *(undefined4 *)(param_1 + 0x1234);
    lVar8 = FUN_1401b4b9c();
    FUN_14019c228(lVar8 + 200,0xe,&local_68,0x42b40000,1);
    DAT_14040a878 = DAT_14040a878 + 237362.0;
    local_68 = *(undefined4 *)(param_1 + 0x1230);
    local_64 = *(undefined4 *)(param_1 + 0x1234);
    lVar8 = FUN_1401b4b9c();
    FUN_14019c228(lVar8 + 200,0xf,&local_68,0x42b40000,1);
  }
  sVar3 = *(short *)(param_1 + 0x1c);
  if ((((((((sVar3 == 0x68a) || (sVar3 == 0x18be)) || (sVar3 == 0x6e2)) ||
         ((sVar3 == 0x1310 || (*(short *)(param_1 + 0x14) == 0x1352)))) ||
        (*(short *)(param_1 + 0x16) == 0x18e4)) || ((sVar3 == 0x790 || (sVar3 == 0x7b2)))) ||
      ((*(short *)(param_1 + 0x16) == 0x8a8 || (sVar3 == 0xc20)))) &&
     (((*(char *)(param_1 + 0x125e) == '\0' && (*(char *)(param_1 + 0x1266) == '\0')) &&
      ((*(byte *)(param_1 + 0x1226) & 1) == 0)))) {
    *(undefined4 *)(param_1 + 0x1318) = 0x3f000000;
  }
  if (((*(short *)(param_1 + 0x12) == 0x6f4) && (*(char *)(param_1 + 0x125e) == '\0')) &&
     ((*(char *)(param_1 + 0x1266) == '\0' &&
      (((*(byte *)(param_1 + 0x1226) & 1) == 0 && (*(longlong *)(param_1 + 0x15d0) != 0)))))) {
    *(undefined4 *)(param_1 + 0x1318) = 0x3f000000;
  }
  if ((((*(short *)(param_1 + 0x1c) == 0x60e) || (*(short *)(param_1 + 0x1c) == 0x792)) &&
      (*(char *)(param_1 + 0x125e) == '\0')) && (*(char *)(param_1 + 0x1266) == '\0')) {
    *(undefined4 *)(param_1 + 0x1318) = 0x3f800000;
  }
  return;
}
