
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_1401ad2ec(longlong param_1,int *param_2)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  char cVar4;
  int iVar5;
  longlong lVar6;
  undefined8 uVar7;
  ulonglong uVar8;
  undefined1 *puVar9;
  undefined1 auStack_108 [32];
  undefined1 local_e8;
  undefined1 local_d8 [16];
  undefined8 local_c8;
  undefined8 local_c0;
  undefined8 local_b8;
  undefined1 *local_b0;
  undefined1 local_a8;
  undefined7 uStack_a7;
  longlong local_98;
  ulonglong local_90;
  undefined1 local_88;
  undefined7 uStack_87;
  undefined8 local_78;
  ulonglong local_70;
  undefined8 local_68 [3];
  ulonglong local_50;
  ulonglong local_48;

  local_b8 = 0xfffffffffffffffe;
  local_48 = DAT_1403fff60 ^ (ulonglong)auStack_108;
  FUN_1401aa80c();
  if (*param_2 == 0) {
    *param_2 = 5;
    param_2[4] = 0;
    if (*(longlong *)(param_2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(param_2 + 0x10),param_2);
    }
  }
  iVar5 = param_2[4];
  if (DAT_14040b380 < 22.9788) {
    DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
  }
  piVar1 = param_2 + 0x24;
  if (*piVar1 == 0) {
    *piVar1 = 5;
    param_2[0x28] = 0;
    if (*(longlong *)(param_2 + 0x34) != 0) {
      FUN_14000b018(*(longlong *)(param_2 + 0x34),piVar1);
    }
  }
  iVar2 = param_2[0x28];
  DAT_14040b37c = DAT_14040b37c + 0x15;
  piVar1 = param_2 + 0x36;
  if (*piVar1 == 0) {
    *piVar1 = 5;
    param_2[0x3a] = 0;
    if (*(longlong *)(param_2 + 0x46) != 0) {
      FUN_14000b018(*(longlong *)(param_2 + 0x46),piVar1);
    }
  }
  iVar3 = param_2[0x3a];
  lVar6 = FUN_1400a6e70();
  lVar6 = FUN_1402564a0(lVar6 + 0x148,iVar5);
  if (lVar6 == 0) {
    uVar8 = FUN_1400999a8("Unable to find netObj %d",iVar5);
  }
  else {
    DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
    local_90 = 0xf;
    local_98 = 0;
    local_a8 = 0;
    FUN_140004d38(&local_a8,param_2 + 0x1a,0,0xffffffffffffffff);
    FUN_1402459fc(lVar6,&local_a8);
    local_b0 = local_d8;
    local_c0 = 0xf;
    local_c8 = 0;
    local_d8[0] = 0;
    FUN_140004d38(local_d8,&local_a8,0,0xffffffffffffffff);
    uVar7 = FUN_140038b88();
    uVar7 = FUN_140086c78(uVar7,local_68,local_d8,0);
    FID_conflict_operator_(&local_a8,uVar7);
    if (0xf < local_50) {
      FUN_140004184(local_68[0],local_50 + 1,1);
    }
    local_70 = 0xf;
    local_78 = 0;
    local_88 = 0;
    puVar9 = &local_a8;
    if (0xf < local_90) {
      puVar9 = (undefined1 *)CONCAT71(uStack_a7,local_a8);
    }
    local_e8 = 0;
    cVar4 = FUN_140285424(puVar9,"player_chat=",&local_88,1);
    if (cVar4 == '\0') {
      FUN_140286150(&local_a8);
    }
    else {
      FUN_140286150(&local_88);
      uVar7 = FUN_14001fda8(local_68,"player_chat=",&local_88);
      FID_conflict_operator_(&local_a8,uVar7);
      if (0xf < local_50) {
        FUN_140004184(local_68[0],local_50 + 1,1);
      }
    }
    uVar7 = FUN_1401b4c10(local_68,&local_a8,1);
    uVar8 = FID_conflict_operator_(&local_a8,uVar7);
    if (0xf < local_50) {
      uVar8 = FUN_140004184(local_68[0],local_50 + 1,1);
    }
    if (local_98 != 0) {
      if (*(longlong *)(param_1 + 0x130) == 0) {
        iVar5 = FUN_1402d3d58();
        uVar8 = (longlong)iVar5 * 0x51eb851f & 0xffffffff;
        if (iVar5 % 100 == 0x5a) {
          uVar8 = (ulonglong)(uint)(int)DAT_14040b378;
          DAT_14040b380 = DAT_14040b380 + (float)(int)DAT_14040b378;
        }
      }
      else {
        local_e8 = iVar3 != 0;
        uVar8 = FUN_1402a4188(param_1 + 0x188,iVar5,&local_a8,iVar2);
      }
    }
    if (0xf < local_70) {
      uVar8 = FUN_140004184(CONCAT71(uStack_87,local_88),local_70 + 1,1);
    }
    local_70 = 0xf;
    local_78 = 0;
    local_88 = 0;
    if (0xf < local_90) {
      uVar8 = FUN_140004184(CONCAT71(uStack_a7,local_a8),local_90 + 1,1);
    }
  }
  return uVar8;
}
