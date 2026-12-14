void FUN_1400b626c(longlong param_1,longlong param_2,undefined4 param_3)

{
  float fVar1;
  float fVar2;
  char cVar3;
  undefined8 uVar4;
  int *piVar5;
  longlong lVar6;
  longlong lVar7;
  longlong lVar8;
  float *pfVar9;
  undefined1 local_res8 [8];
  ulonglong in_stack_ffffffffffffff58;
  uint uVar10;
  float local_88;
  float local_84;
  float local_78;
  float local_74;
  undefined1 local_68 [16];
  undefined8 local_58;
  undefined8 local_50;

  DAT_14040a874 = DAT_14040a874 + 0x26;
  lVar8 = 0;
  if (*(longlong *)(param_1 + 0x15d0) != 0) {
    if (param_2 == 0) {
      FUN_1400999a8("Error, no tile");
    }
    else {
      DAT_14040a878 = DAT_14040a878 + 5.0;
      uVar4 = FUN_1400a20d8();
      piVar5 = (int *)FUN_140278860(uVar4,param_3);
      if (piVar5 != (int *)0x0) {
        if (piVar5[1] == 0x70) {
          DAT_14040a878 = DAT_14040a878 + 7.0;
          lVar6 = FUN_1401b4bb8();
          if (lVar6 == 0) {
            return;
          }
          lVar6 = FUN_1400a6e70();
          lVar7 = FUN_1400a6e70();
          uVar4 = FUN_1401b4bb8();
          lVar6 = FUN_14029f354(uVar4,*(undefined4 *)(lVar7 + 0x108),*(undefined4 *)(lVar6 + 0x10c))
          ;
          if (lVar6 == 0) {
            return;
          }
          lVar6 = *(longlong *)(lVar6 + 0x28);
          if (lVar6 == 0) {
            return;
          }
          if ((*(char *)(lVar6 + 8) != '>') && (*(char *)(lVar6 + 8) != 'G')) {
            return;
          }
          if (*(longlong *)(lVar6 + 0xd0) == 0) {
            return;
          }
          if ((*(char *)(lVar6 + 8) == '>') || (*(char *)(lVar6 + 8) == 'G')) {
            lVar8 = *(longlong *)(lVar6 + 0xd0);
          }
          if (*(int *)(lVar8 + 4) == 0) {
            return;
          }
        }
        uVar4 = FUN_1400a6e70();
        cVar3 = FUN_1401ab618(uVar4,piVar5);
        if ((cVar3 != '\0') || (piVar5[1] == 0x38)) {
          if ((piVar5[1] == 0x70) && (lVar8 = FUN_1400a6e70(), *(int *)(lVar8 + 0x104) != 0)) {
            lVar8 = FUN_1400a6e70();
            param_3 = *(undefined4 *)(lVar8 + 0x104);
          }
          fVar1 = *(float *)(param_1 + 0x1248);
          fVar2 = *(float *)(param_1 + 0x1240);
          pfVar9 = (float *)FUN_14028f8e4(param_2,local_res8);
          local_84 = pfVar9[1] + 28.8;
          local_88 = *pfVar9 + 16.0;
          local_74 = *(float *)(param_1 + 0x1244) - 0.0;
          local_78 = *(float *)(param_1 + 0x1240) - (20.0 - (fVar1 - fVar2) * 0.5);
          uVar4 = FUN_1401b4b48();
          FUN_1401c4960(uVar4,param_3,1,&local_78,&local_88);
          return;
        }
        if (piVar5[1] == 8) {
          lVar8 = FUN_1400a6e70();
          cVar3 = FUN_14029a7e4(*(undefined8 *)(lVar8 + 0x128));
          uVar10 = (uint)(in_stack_ffffffffffffff58 >> 0x20);
          if (cVar3 != '\0') {
            lVar8 = *(longlong *)(param_1 + 0x15d0);
            if ((*(char *)(lVar8 + 0x221) == '\0') && (*(char *)(lVar8 + 0x222) == '\0')) {
              return;
            }
            if ((*(byte *)(lVar8 + 0x230) & 1) == 0) {
              return;
            }
          }
          if (*piVar5 == 0x336) {
            pfVar9 = (float *)FUN_14028f8e4(param_2,local_res8);
            fVar1 = *pfVar9;
            fVar2 = pfVar9[1];
            if (*(char *)(param_1 + 0x1266) == '\0') {
              lVar8 = FUN_1401b4b9c();
              FUN_14019a410(lVar8 + 200,0x24,fVar1 + 16.0,fVar2 + 16.0,
                            in_stack_ffffffffffffff58 & 0xffffffff00000000,0x3f800000,0,0);
            }
            local_50 = 0xf;
            local_58 = 0;
            local_68[0] = 0;
            FUN_140004e60(local_68,"audio/splash.wav",0x10);
            FUN_1402448a4(*(undefined8 *)(param_1 + 0x15d0),local_68);
            return;
          }
          pfVar9 = (float *)FUN_14028f8e4(param_2,local_res8);
          DAT_14040a878 = DAT_14040a878 + 6.0;
          fVar1 = *pfVar9;
          fVar2 = pfVar9[1];
          if (*(char *)(param_1 + 0x1266) != '\0') {
            return;
          }
          lVar8 = FUN_1401b4b9c();
          FUN_14019a410(lVar8 + 200,1,fVar1 + 16.0,fVar2 + 16.0,(ulonglong)uVar10 << 0x20,0x3f800000
                        ,0,0);
          return;
        }
      }
      if ((*(short *)(param_1 + 0x12) == 0x6f4) && ((*(byte *)(param_1 + 0x1226) & 1) == 0)) {
        local_50 = 0xf;
        local_58 = 0;
        local_68[0] = 0;
        FUN_140004e60(local_68,"audio/lb_sfx2.wav",0x11);
        FUN_1402448a4(*(undefined8 *)(param_1 + 0x15d0),local_68);
      }
      *(undefined1 *)(param_1 + 0x1294) = 5;
      *(undefined4 *)(param_1 + 0x12d8) = 0;
      *(undefined4 *)(param_1 + 0x129c) = 0;
      *(float *)(param_1 + 0x12fc) = (float)*(byte *)(param_2 + 10) * 32.0 + 16.0;
      *(float *)(param_1 + 0x1300) = (float)*(byte *)(param_2 + 0xb) * 32.0 + 16.0;
    }
  }
  return;
}
