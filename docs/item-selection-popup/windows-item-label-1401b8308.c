/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401b8308(undefined4 *param_1,longlong param_2)

{
  undefined8 uVar1;
  undefined8 uVar2;
  undefined1 auStack_128 [32];
  undefined4 local_108;
  undefined4 local_104;
  undefined8 local_f8;
  undefined1 local_f0;
  undefined7 uStack_ef;
  undefined8 local_e0;
  ulonglong local_d8;
  undefined1 local_d0;
  undefined7 uStack_cf;
  undefined8 local_c0;
  ulonglong local_b8;
  undefined1 local_b0;
  undefined7 uStack_af;
  undefined8 local_a0;
  ulonglong local_98;
  undefined1 local_90;
  undefined7 uStack_8f;
  undefined8 local_80;
  ulonglong local_78;
  undefined1 local_70;
  undefined7 uStack_6f;
  undefined8 local_60;
  ulonglong local_58;
  undefined8 local_50 [3];
  ulonglong local_38;
  ulonglong local_30;

  local_f8 = 0xfffffffffffffffe;
  local_30 = DAT_1403fff60 ^ (ulonglong)auStack_128;
  local_b8 = 0xf;
  local_c0 = 0;
  local_d0 = 0;
  DAT_14040b3a4 = DAT_14040b3a4 - ((int)DAT_14040b3a0 + (int)DAT_14040b3a8);
  if (*(ushort *)(param_2 + 0xe0) < 999) {
    uVar1 = FUN_1401b87e4(local_50);
    uVar2 = FUN_140272220(param_2,&local_f0,1);
    uVar2 = FUN_1400313b0(&local_70,uVar2," (Rarity: `$");
    uVar1 = FUN_14006b57c(&local_90,uVar2,uVar1);
    uVar1 = FUN_1400313b0(&local_b0,uVar1,&DAT_14034c96c);
    FID_conflict_operator_(&local_d0,uVar1);
    if (0xf < local_98) {
      FUN_140004184(CONCAT71(uStack_af,local_b0),local_98 + 1,1);
    }
    local_98 = 0xf;
    local_a0 = 0;
    local_b0 = 0;
    if (0xf < local_78) {
      FUN_140004184(CONCAT71(uStack_8f,local_90),local_78 + 1,1);
    }
    local_78 = 0xf;
    local_80 = 0;
    local_90 = 0;
    if (0xf < local_58) {
      FUN_140004184(CONCAT71(uStack_6f,local_70),local_58 + 1,1);
    }
    local_58 = 0xf;
    local_60 = 0;
    local_70 = 0;
    if (0xf < local_d8) {
      FUN_140004184(CONCAT71(uStack_ef,local_f0),local_d8 + 1,1);
    }
    local_d8 = 0xf;
    local_e0 = 0;
    local_f0 = 0;
  }
  else {
    uVar1 = FUN_140272220(param_2,local_50,1);
    FID_conflict_operator_(&local_d0,uVar1);
  }
  if (0xf < local_38) {
    FUN_140004184(local_50[0],local_38 + 1,1);
  }
  local_d8 = 0xf;
  local_e0 = 0;
  local_f0 = 0;
  FUN_140004d38(&local_f0,&local_d0,0,0xffffffffffffffff);
  local_108 = *param_1;
  local_104 = param_1[1];
  FUN_14020ab48(&local_108,&local_f0);
  if (0xf < local_b8) {
    FUN_140004184(CONCAT71(uStack_cf,local_d0),local_b8 + 1,1);
  }
  return;
}
