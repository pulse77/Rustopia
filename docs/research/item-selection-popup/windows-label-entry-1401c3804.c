/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1401c3804(longlong param_1,longlong param_2)

{
  int *piVar1;
  float fVar2;
  int iVar3;
  int iVar4;
  undefined8 uVar5;
  longlong lVar6;
  longlong lVar7;
  longlong *plVar8;
  float *pfVar9;
  undefined1 local_res8 [8];
  undefined4 local_68;
  undefined4 local_64;
  float local_58;
  float local_54;
  undefined1 local_48 [16];
  undefined8 local_38;
  undefined8 local_30;

  if (DAT_14040b418 < 115.316) {
    _DAT_14040b414 = _DAT_14040b414 - DAT_14040b410;
  }
  piVar1 = (int *)(param_2 + 0x90);
  if (*piVar1 == 0) {
    *piVar1 = 5;
    *(undefined4 *)(param_2 + 0xa0) = 0;
    if (*(longlong *)(param_2 + 0xd0) != 0) {
      FUN_14000b018(*(longlong *)(param_2 + 0xd0),piVar1);
    }
  }
  uVar5 = FUN_1400a2050();
  FUN_140008824(uVar5,*(undefined4 *)(param_2 + 0xa0));
  FUN_1400251c4(*(undefined8 *)(param_1 + 0x40),0xc1200000,0,100);
  iVar3 = *(int *)(param_1 + 0x104);
  lVar6 = FUN_1400a20d8();
  lVar6 = *(longlong *)(lVar6 + 8);
  uVar5 = FUN_1400a6e70();
  lVar7 = FUN_1401a9618(uVar5);
  if (lVar7 != 0) {
    uVar5 = FUN_1400a6e70();
    lVar7 = FUN_1401a9618(uVar5);
    if (*(int *)(lVar7 + 0x48) == *(int *)(param_1 + 0x100)) {
      plVar8 = (longlong *)FUN_1400a20b8();
      local_38 = 0;
      local_30 = 0xf;
      local_48[0] = 0;
      FUN_140004e60(local_48,"audio/click.wav");
      (**(code **)(*plVar8 + 0x18))(plVar8,local_48,0,0,1,0);
      lVar6 = FUN_1400a6e70();
      FUN_14022c898(*(undefined8 *)(lVar6 + 0x238),*(undefined4 *)(param_1 + 0x104));
      if (DAT_14040b418 < 101.936) {
        _DAT_14040b414 = _DAT_14040b414 - DAT_14040b410;
      }
    }
    else {
      iVar4 = FUN_1402d3d58();
      if (iVar4 % 100 == 0x3a) {
        DAT_14040b418 = DAT_14040b418 + (float)(int)DAT_14040b410;
      }
      if (*(int *)(param_1 + 0x104) == 0) {
        if (DAT_14040b418 < 122.937) {
          _DAT_14040b414 = _DAT_14040b414 - DAT_14040b410;
        }
        plVar8 = (longlong *)FUN_1400a20b8();
        local_38 = 0;
        local_30 = 0xf;
        local_48[0] = 0;
        FUN_140004e60(local_48,"audio/cant_place_tile.wav",0x19);
        (**(code **)(*plVar8 + 0x18))(plVar8,local_48,0,0,1,0);
        DAT_14040b418 = DAT_14040b418 + 117390.0;
      }
      else {
        plVar8 = (longlong *)FUN_1400a20b8();
        local_38 = 0;
        local_30 = 0xf;
        local_48[0] = 0;
        FUN_140004e60(local_48,"audio/click.wav");
        (**(code **)(*plVar8 + 0x18))(plVar8,local_48,0,0,1,0);
        fVar2 = **(float **)(param_1 + 0xe0);
        local_68 = 0;
        local_64 = 0;
        pfVar9 = (float *)FUN_14002f710(local_res8,*(undefined8 *)(param_1 + 0x40),&local_68);
        local_58 = fVar2 * 0.5 + *pfVar9;
        local_54 = pfVar9[1] + 0.0;
        FUN_1401b8308(&local_58,(longlong)iVar3 * 0x378 + lVar6);
      }
    }
  }
  return;
}
