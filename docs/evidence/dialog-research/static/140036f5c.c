/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140036f5c(longlong param_1)

{
  int iVar1;
  ulonglong uVar2;
  float *pfVar3;
  undefined8 *puVar4;
  undefined8 uVar5;
  longlong lVar6;
  undefined8 *puVar7;
  longlong lVar8;
  float fVar9;
  undefined1 auStack_98 [32];
  float local_78;
  float local_74;
  float local_70;
  float local_6c;
  undefined1 *local_68;
  undefined8 local_60;
  undefined1 local_58;
  undefined7 uStack_57;
  undefined8 local_48;
  ulonglong local_40;
  undefined8 local_38 [3];
  ulonglong local_20;
  ulonglong local_18;
  
  local_60 = 0xfffffffffffffffe;
  local_18 = DAT_1403fff60 ^ (ulonglong)auStack_98;
  FUN_14006d008(&local_78);
  if (**(int **)(param_1 + 0x138) == 0) {
    if (**(int **)(param_1 + 0x188) == 0) {
      lVar6 = *(longlong *)(param_1 + 0x110);
      lVar8 = param_1 + 400;
      if (lVar8 == lVar6) goto LAB_140037083;
    }
    else {
      uVar5 = FUN_140038654(param_1,&local_58,*(undefined8 *)(param_1 + 0x110));
      lVar6 = param_1 + 400;
      FID_conflict_operator_(lVar6,uVar5);
      if (0xf < local_40) {
        FUN_140004184(CONCAT71(uStack_57,local_58),local_40 + 1,1);
      }
      lVar8 = *(longlong *)(param_1 + 0x110);
      if (lVar8 == lVar6) goto LAB_140037083;
    }
    FUN_140004d38(lVar8,lVar6,0,0xffffffffffffffff);
  }
  else if (**(int **)(param_1 + 0x138) == 1) {
    puVar7 = (undefined8 *)(param_1 + 400);
    *(undefined8 *)(param_1 + 0x1a0) = 0;
    puVar4 = puVar7;
    if (0xf < *(ulonglong *)(param_1 + 0x1a8)) {
      puVar4 = (undefined8 *)*puVar7;
    }
    *(undefined1 *)puVar4 = 0;
    uVar2 = *(ulonglong *)(*(longlong *)(param_1 + 0x110) + 0x10);
    if (*(ulonglong *)(param_1 + 0x1a0) < uVar2) {
      FUN_140014bfc(puVar7,uVar2 - *(longlong *)(param_1 + 0x1a0),0x2a);
    }
    else {
      *(ulonglong *)(param_1 + 0x1a0) = uVar2;
      if (0xf < *(ulonglong *)(param_1 + 0x1a8)) {
        puVar7 = (undefined8 *)*puVar7;
      }
      *(undefined1 *)((longlong)puVar7 + uVar2) = 0;
    }
  }
LAB_140037083:
  if (**(int **)(param_1 + 0x1b0) == 1) {
    local_68 = &local_58;
    local_40 = 0xf;
    local_48 = 0;
    local_58 = 0;
    FUN_140004d38(&local_58,param_1 + 400,0,0xffffffffffffffff);
    uVar5 = FUN_140038b88();
    uVar5 = FUN_140086c78(uVar5,local_38,&local_58,1);
    FID_conflict_operator_(param_1 + 400,uVar5);
    if (0xf < local_20) {
      FUN_140004184(local_38[0],local_20 + 1,1);
    }
  }
  iVar1 = **(int **)(param_1 + 0x130);
  lVar6 = FUN_1400a2050();
  FUN_14005d5a8(lVar6 + 0x3a0 + (longlong)iVar1 * 400,&local_78,param_1 + 400,
                **(undefined4 **)(param_1 + 0x120));
  pfVar3 = *(float **)(param_1 + 0xf0);
  *pfVar3 = local_70 - local_78;
  pfVar3[1] = local_6c - local_74;
  if (**(int **)(param_1 + 0x148) != 0) {
    local_40 = 0xf;
    local_48 = 0;
    local_58 = 0;
    FUN_140004d38(&local_58,*(undefined8 *)(param_1 + 0x110),0,0xffffffffffffffff);
    FUN_1400a027c(&local_58);
  }
  iVar1 = **(int **)(param_1 + 0x130);
  lVar6 = FUN_1400a2050();
  fVar9 = (float)FUN_14005ef08(lVar6 + 0x3a0 + (longlong)iVar1 * 400,
                               *(undefined4 *)(*(longlong *)(param_1 + 0x120) + 4));
  *(float *)(*(longlong *)(param_1 + 0xe8) + 4) = fVar9 + 6.0;
  return;
}
