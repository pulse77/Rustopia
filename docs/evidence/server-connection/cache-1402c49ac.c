
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Removing unreachable block (ram,0x0001402c4cf8) */

void FUN_1402c49ac(int param_1,undefined8 *param_2,undefined8 *param_3)

{
  ulonglong uVar1;
  int iVar2;
  longlong lVar3;
  undefined8 uVar4;
  longlong lVar5;
  longlong *plVar6;
  undefined1 auStack_118 [32];
  uint local_f8;
  undefined1 local_f0;
  undefined4 local_e8 [2];
  undefined1 *local_e0;
  undefined1 local_d8 [16];
  undefined8 local_c8;
  undefined8 local_c0;
  undefined1 local_b8 [16];
  undefined8 local_a8;
  undefined8 local_a0;
  undefined8 local_98;
  undefined8 *local_90;
  undefined8 *local_88;
  undefined1 local_80;
  undefined7 uStack_7f;
  undefined8 local_70;
  ulonglong local_68;
  undefined1 local_60;
  undefined7 uStack_5f;
  undefined8 local_50;
  ulonglong local_48;
  ulonglong local_40;

  local_98 = 0xfffffffffffffffe;
  local_40 = DAT_1403fff60 ^ (ulonglong)auStack_118;
  local_90 = param_2;
  local_88 = param_3;
  FUN_1400999a8("Processing connection...");
  if (param_2 != &DAT_1403fef38) {
    FUN_140004d38(&DAT_1403fef38,param_2,0,0xffffffffffffffff);
  }
  if (param_3 != &DAT_1403fef58) {
    FUN_140004d38(&DAT_1403fef58,param_3,0,0xffffffffffffffff);
  }
  lVar3 = FUN_1400a6e18();
  if (*(int *)(*(longlong *)(lVar3 + 0x1010) + 0x150) < 2) {
    local_e0 = local_d8;
    local_c0 = 0xf;
    local_c8 = 0;
    local_d8[0] = 0;
    FUN_140004e60(local_d8,"items.dat",9);
    uVar4 = FUN_1400a6e18();
    FUN_1400a5a88(uVar4,&local_60,local_d8);
    iVar2 = 0;
    local_e0 = local_b8;
    local_a0 = 0xf;
    local_a8 = 0;
    local_b8[0] = 0;
    FUN_140004d38(local_b8,&local_60,0,0xffffffffffffffff);
    uVar4 = FUN_1400a20a8();
    local_f8 = local_f8 & 0xffffff00;
    lVar3 = FUN_140055f30(uVar4,local_b8,local_e8,0);
    if (lVar3 != 0) {
      iVar2 = FUN_14008c084(lVar3,local_e8[0]);
    }
    if (iVar2 == param_1) {
      uVar4 = FUN_1400a20d8();
      FUN_1402795a4(uVar4,lVar3,1);
      FUN_1402c4d2c();
    }
    else {
      local_68 = 0xf;
      local_70 = 0;
      local_80 = 0;
      FUN_140004e60(&local_80,"action|refresh_item_data\n",0x19);
      lVar5 = FUN_1400a6e18();
      FUN_14028503c(2,&local_80,*(undefined8 *)(*(longlong *)(lVar5 + 0x1010) + 0xe8));
      if (0xf < local_68) {
        FUN_140004184(CONCAT71(uStack_7f,local_80),local_68 + 1,1);
      }
      uVar4 = FUN_1400a6ea0();
      FUN_1402a5c80(uVar4);
      FUN_1400f6d68();
      plVar6 = (longlong *)FUN_1400a20b8();
      local_f0 = 1;
      local_f8 = 0;
      (**(code **)(*plVar6 + 0x60))(plVar6,1,1,0);
    }
    if (lVar3 != 0) {
      FUN_1402c8cd4(lVar3);
    }
    DAT_14050bea8 = DAT_14050bea8 + 188485.0;
    if (0xf < local_48) {
      FUN_140004184(CONCAT71(uStack_5f,local_60),local_48 + 1,1);
    }
    local_48 = 0xf;
    local_50 = 0;
    local_60 = 0;
    if (0xf < (ulonglong)param_2[3]) {
      FUN_140004184(*param_2,param_2[3] + 1,1);
    }
    param_2[3] = 0xf;
    param_2[2] = 0;
    if (0xf < (ulonglong)param_2[3]) {
      param_2 = (undefined8 *)*param_2;
    }
    *(undefined1 *)param_2 = 0;
    uVar1 = param_3[3];
  }
  else {
    local_68 = 0xf;
    local_70 = 0;
    local_80 = 0;
    FUN_140004e60(&local_80,"action|enter_game\n",0x12);
    lVar3 = FUN_1400a6e18();
    FUN_14028503c(2,&local_80,*(undefined8 *)(*(longlong *)(lVar3 + 0x1010) + 0xe8));
    if (0xf < local_68) {
      FUN_140004184(CONCAT71(uStack_7f,local_80),local_68 + 1,1);
    }
    if (0xf < (ulonglong)param_2[3]) {
      FUN_140004184(*param_2,param_2[3] + 1,1);
    }
    param_2[3] = 0xf;
    param_2[2] = 0;
    if (0xf < (ulonglong)param_2[3]) {
      param_2 = (undefined8 *)*param_2;
    }
    *(undefined1 *)param_2 = 0;
    uVar1 = param_3[3];
  }
  if (0xf < uVar1) {
    FUN_140004184(*param_3,uVar1 + 1,1);
  }
  param_3[3] = 0xf;
  param_3[2] = 0;
  *(undefined1 *)param_3 = 0;
  return;
}
