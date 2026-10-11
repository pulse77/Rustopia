void FUN_1401bf150(longlong param_1,longlong param_2)

{
  float fVar1;
  undefined4 uVar2;
  undefined4 uVar3;
  int iVar4;
  undefined8 uVar5;
  longlong lVar6;
  longlong lVar7;
  longlong *plVar8;
  float *pfVar9;
  int *piVar10;
  undefined1 local_res10 [8];
  uint in_stack_ffffffffffffff80;
  undefined4 local_68;
  undefined4 local_64;
  float local_58;
  float local_54;
  undefined1 local_48 [16];
  undefined8 local_38;
  undefined8 local_30;

  piVar10 = (int *)(param_2 + 0x90);
  if (*piVar10 == 0) {
    *piVar10 = 5;
    *(undefined4 *)(param_2 + 0xa0) = 0;
    if (*(longlong *)(param_2 + 0xd0) != 0) {
      FUN_14000b018(*(longlong *)(param_2 + 0xd0),piVar10);
    }
  }
  uVar5 = FUN_1400a2050();
  FUN_140008824(uVar5,*(undefined4 *)(param_2 + 0xa0));
  DAT_14040b3fc = DAT_14040b3fc - ((int)DAT_14040b3f8 + (int)DAT_14040b400);
  uVar5 = FUN_1400a6e70();
  lVar6 = FUN_1401a9618(uVar5);
  if (lVar6 != 0) {
    uVar5 = FUN_1400a6e70();
    lVar6 = FUN_1401a9618(uVar5);
    if (-1 < *(int *)(lVar6 + 0x1bdc)) {
      uVar5 = FUN_1400a6e70();
      lVar6 = FUN_1401a9618(uVar5);
      lVar6 = FUN_14015923c(*(undefined4 *)(lVar6 + 0x1bdc));
      if (lVar6 != 0) {
        uVar5 = FUN_1400a6e70();
        uVar5 = FUN_1401a9618(uVar5);
        lVar7 = FUN_1401563c4(lVar6,uVar5);
        if (lVar7 != 0) {
          iVar4 = *(int *)(param_1 + 0xe8);
          if (*(int *)(lVar7 + 0x1e34) == iVar4) {
            return;
          }
          if ((iVar4 == 3) && (*(int *)(lVar7 + 0x324) == 0)) {
            return;
          }
          *(int *)(lVar7 + 0x1e34) = iVar4;
          FUN_1400251c4(*(undefined8 *)(param_1 + 0x40),0xc1200000,0,100);
          plVar8 = (longlong *)FUN_1400a20b8();
          local_38 = 0;
          local_48[0] = 0;
          local_30 = 0xf;
          FUN_140004e60(local_48,"audio/click.wav",0xf);
          (**(code **)(*plVar8 + 0x18))
                    (plVar8,local_48,0,0,1,in_stack_ffffffffffffff80 & 0xffffff00);
          uVar5 = FUN_1400a6e70();
          lVar7 = FUN_1401a9618(uVar5);
          iVar4 = *(int *)(param_1 + 0xe8);
          uVar2 = *(undefined4 *)(lVar6 + 8);
          uVar3 = *(undefined4 *)(lVar7 + 0x48);
          uVar5 = FUN_1400a6e70();
          FUN_1401ab3f4(uVar5,10,uVar2,uVar3,0,iVar4 + 1,0,0);
          return;
        }
      }
    }
  }
  uVar5 = FUN_1400a6e70();
  iVar4 = FUN_1401a9894(uVar5,*(undefined4 *)(param_1 + 0xe8));
  if (iVar4 == 0) {
    plVar8 = (longlong *)FUN_1400a20b8();
    local_38 = 0;
    local_48[0] = 0;
    local_30 = 0xf;
    FUN_140004e60(local_48,"audio/cant_place_tile.wav",0x19);
    (**(code **)(*plVar8 + 0x18))(plVar8,local_48,0,0,1,in_stack_ffffffffffffff80 & 0xffffff00);
  }
  else {
    FUN_1400251c4(*(undefined8 *)(param_1 + 0x40),0xc1200000,0,100);
    DAT_14040b3fc = DAT_14040b3fc + 1;
    uVar5 = FUN_1400a6e70();
    iVar4 = FUN_1401a9894(uVar5,*(undefined4 *)(param_1 + 0xe8));
    lVar6 = FUN_1400a20d8();
    piVar10 = (int *)((longlong)iVar4 * 0x378 + *(longlong *)(lVar6 + 8));
    if (*(int *)(param_1 + 0xe8) == 0) {
      lVar6 = FUN_1400a6e70();
      iVar4 = *piVar10;
      if (iVar4 == *(int *)(lVar6 + 0x1f0)) {
        if (iVar4 == 0x12) {
          lVar6 = FUN_1400a6e70();
          lVar6 = FUN_140289fb4(lVar6 + 0x1b0,0x20);
          if (lVar6 != 0) {
            lVar6 = FUN_1400a20d8();
            piVar10 = (int *)(*(longlong *)(lVar6 + 8) + 0x6f00);
            lVar6 = FUN_1400a6e70();
            FUN_14028a300(lVar6 + 0x1b0,*(undefined4 *)(param_1 + 0xe8),*piVar10);
          }
        }
        else if (iVar4 == 0x20) {
          lVar6 = FUN_1400a6e70();
          lVar6 = FUN_140289fb4(lVar6 + 0x1b0,0x12);
          if (lVar6 != 0) {
            lVar6 = FUN_1400a20d8();
            piVar10 = (int *)(*(longlong *)(lVar6 + 8) + 0x3e70);
            lVar6 = FUN_1400a6e70();
            FUN_14028a300(lVar6 + 0x1b0,*(undefined4 *)(param_1 + 0xe8),*piVar10);
            if (DAT_14040b400 < 103.685) {
              DAT_14040b3fc = DAT_14040b3fc - DAT_14040b3f8;
            }
          }
        }
      }
    }
    if ((*piVar10 != 0x12) && (*piVar10 != 0x20)) {
      fVar1 = **(float **)(param_1 + 0xe0);
      local_68 = 0;
      local_64 = 0;
      pfVar9 = (float *)FUN_14002f710(local_res10,*(undefined8 *)(param_1 + 0x40),&local_68);
      local_58 = fVar1 * 0.5 + *pfVar9;
      local_54 = pfVar9[1] + 0.0;
      FUN_1401b8308(&local_58,piVar10);
      DAT_14040b400 = DAT_14040b400 + 5.0;
    }
    FUN_1401b8284(piVar10);
    uVar5 = FUN_1400a6e70();
    FUN_1401a9860(uVar5,*piVar10);
    FUN_1401b8224(*(undefined4 *)(param_1 + 0xe8));
  }
  return;
}
