
void FUN_1400b7ca4(longlong param_1,int param_2,int param_3,byte param_4,char param_5)

{
  longlong lVar1;
  float fVar2;
  float fVar3;
  float fVar4;
  undefined4 local_98;
  undefined4 local_94;
  undefined4 local_88;
  undefined4 local_84;
  undefined1 local_78 [16];
  undefined8 local_68;
  undefined8 local_60;
  
  if (*(char *)(param_1 + 0x125e) != '\0') {
    return;
  }
  fVar2 = (float)FUN_14000ebec((undefined4 *)(param_1 + 0x1238));
  if ((fVar2 < 100.0) && (param_5 == '\0')) {
    return;
  }
  local_88 = *(undefined4 *)(param_1 + 0x1238);
  local_84 = *(undefined4 *)(param_1 + 0x123c);
  local_98 = 0;
  local_94 = 0;
  fVar2 = (float)FUN_14008bb6c(&local_88,&local_98);
  if (fVar2 < 0.0) {
    fVar2 = fVar2 + 360.0;
  }
  if (360.0 <= fVar2) {
    fVar2 = fVar2 + -360.0;
  }
  if ((fVar2 <= 225.0) || (315.0 <= fVar2)) {
    if ((fVar2 <= 45.0) || (135.0 <= fVar2)) {
      if ((135.0 <= fVar2) && (fVar2 <= 225.0)) {
        DAT_14040a874 = DAT_14040a874 + 1;
        fVar4 = (float)param_4 * 180.0 + 0.0;
        fVar2 = (float)param_2 * 32.0 + 32.0;
        fVar3 = (float)param_3 * 32.0 + 16.0;
        goto LAB_1400b7efa;
      }
      fVar2 = (float)param_2 * 32.0;
      if (DAT_14040a878 < 81.9434) {
        DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
      }
      fVar4 = 180.0;
      fVar3 = (float)param_3 * 32.0 + 16.0;
    }
    else {
      fVar4 = 270.0;
      DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
      fVar2 = (float)param_2 * 32.0 + 16.0;
      fVar3 = (float)param_3 * 32.0;
    }
    fVar4 = fVar4 - (float)param_4 * 180.0;
  }
  else {
    fVar4 = (float)param_4 * 180.0 + 90.0;
    fVar2 = (float)param_2 * 32.0 + 16.0;
    fVar3 = (float)param_3 * 32.0 + 32.0;
  }
LAB_1400b7efa:
  if (*(char *)(param_1 + 0x1266) == '\0') {
    lVar1 = FUN_1401b4b9c();
    FUN_14019a410(lVar1 + 200,0x22,fVar2,fVar3,fVar4,0,0,0);
  }
  if ((*(float *)(param_1 + 0x12f0) <= 0.0) && (*(longlong *)(param_1 + 0x15d0) != 0)) {
    local_68 = 0;
    local_60 = 0xf;
    local_78[0] = 0;
    FUN_140004e60(local_78,"audio/splash.wav",0x10);
    FUN_1402448a4(*(undefined8 *)(param_1 + 0x15d0),local_78);
  }
  *(undefined4 *)(param_1 + 0x12f0) = 0x3e4ccccd;
  return;
}

