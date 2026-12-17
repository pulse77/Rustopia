undefined8 FUN_1400d6708(longlong param_1)
{
  float fVar1;
  short sVar2;
  int iVar3;
  undefined8 uVar4;
  longlong lVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  sVar2 = *(short *)(param_1 + 0x1a);
  if ((((sVar2 == 0x622) || (sVar2 == 0x6ae)) || (sVar2 == 0x6b0)) || (sVar2 == 0x179c)) {
    FUN_1400c1a24(param_1);
  }
  else if (sVar2 == 0x6b2) {
    FUN_1400c1d14(param_1);
  }
  else if (sVar2 == 0x1224) {
    FUN_1400c1f1c(param_1);
  }
  else {
    if (sVar2 != 0x1c4e) {
      if (sVar2 != 0x1f3c) {
        return 0;
      }
      FUN_1400c2338(param_1);
      FUN_1400cfa30(param_1);
      if (*(char *)(param_1 + 0x125e) == '\0') {
        uVar4 = FUN_1401b4b9c();
        FUN_1402a9798(uVar4,*(undefined4 *)(param_1 + 0x1230),*(undefined4 *)(param_1 + 0x1234),
                      0x1f3c);
      }
      *(undefined4 *)(param_1 + 0x1358) = 0x15;
      fVar6 = (float)FUN_14008c478(0xc0800000,0x40800000);
      fVar1 = *(float *)(param_1 + 0x1230);
      fVar8 = *(float *)(param_1 + 0x1234);
      fVar7 = (float)FUN_14008c478(0xc0800000);
      fVar8 = floorf(fVar8);
      iVar3 = FUN_14008c41c(6);
      if (iVar3 != 0) {
        return 1;
      }
      iVar3 = FUN_14008c41c(3);
      if (iVar3 == 0) {
        lVar5 = FUN_1401b4b9c();
        uVar4 = 0x16;
      }
      else {
        lVar5 = FUN_1401b4b9c();
        uVar4 = 0x17;
      }
      FUN_14019a410(lVar5 + 200,uVar4,fVar6 + (fVar1 - 20.0),fVar7 + (fVar8 - 40.0),0,0x3f800000,0,0
                   );
      return 1;
    }
    FUN_1400c2338(param_1);
  }
  FUN_1400cfa30(param_1);
  return 1;
}
