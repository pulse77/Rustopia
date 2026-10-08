
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140275e38(longlong param_1,undefined8 param_2)

{
  undefined1 *puVar1;
  char cVar2;
  int iVar3;
  int iVar4;
  undefined8 uVar5;
  undefined8 uVar6;
  undefined1 auStack_128 [32];
  undefined8 *local_108;
  undefined8 local_100;
  undefined8 local_f8 [2];
  undefined8 local_e8;
  ulonglong local_e0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_d8 [16];
  undefined8 local_c8;
  undefined8 local_c0;
  undefined1 local_b8 [16];
  undefined8 local_a8;
  undefined8 local_a0;
  undefined1 local_98 [16];
  undefined8 local_88;
  undefined8 local_80;
  undefined1 local_78;
  undefined8 local_68 [3];
  ulonglong local_50;
  ulonglong local_48;

  local_100 = 0xfffffffffffffffe;
  local_48 = DAT_1403fff60 ^ (ulonglong)auStack_128;
  local_c0 = 0xf;
  local_c8 = 0;
  local_d8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  if ((*(longlong *)(param_1 + 0x48) != 0) && (*(int *)(param_1 + 0x30) != 0)) {
    local_108 = local_68;
    uVar5 = FUN_14001fda8(local_68,"game/",param_1 + 0x38);
    uVar6 = FUN_1400a6e18();
    uVar5 = FUN_1400a5b5c(uVar6,local_f8,uVar5);
    FID_conflict_operator_(local_d8,uVar5);
    if (0xf < local_e0) {
      FUN_140004184(CONCAT71(local_f8[0]._1_7_,(undefined1)local_f8[0]),local_e0 + 1,1);
    }
    cVar2 = FUN_140280d44(local_d8,param_2);
    if (cVar2 == '\0') {
      DAT_14040b9f0 = DAT_14040b9f0 + 4;
      local_e0 = 0xf;
      local_e8 = 0;
      local_f8[0]._0_1_ = 0;
      FUN_140004d38(local_f8,local_d8,0,0xffffffffffffffff);
      iVar3 = FUN_14008c0e4(local_f8,0);
      if (DAT_14040b9f4 < 44.6419) {
        DAT_14040b9f0 = DAT_14040b9f0 - DAT_14040b9ec;
      }
      local_a0 = 0xf;
      local_a8 = 0;
      local_b8[0] = 0;
      local_80 = 0xf;
      local_88 = 0;
      local_98[0] = 0;
      DAT_14040b9f0 = DAT_14040b9f0 + 0x19;
      FUN_140004d38(local_98,local_d8,0,0xffffffffffffffff);
      uVar5 = FUN_14001fda8(local_f8,"game/",param_1 + 0x38);
      FID_conflict_operator_(local_b8,uVar5);
      if (0xf < local_e0) {
        FUN_140004184(CONCAT71(local_f8[0]._1_7_,(undefined1)local_f8[0]),local_e0 + 1,1);
      }
      local_78 = iVar3 != *(int *)(param_1 + 0x30);
      FUN_140284ad8(param_2,local_b8);
      FUN_140088734(local_b8);
    }
  }
  if ((*(longlong *)(param_1 + 0xf8) != 0) && (*(int *)(param_1 + 0x108) != 0)) {
    DAT_14040b9f4 = DAT_14040b9f4 + 2.0;
    local_108 = local_f8;
    puVar1 = (undefined1 *)(param_1 + 0xe8);
    local_e0 = 0xf;
    local_e8 = 0;
    local_f8[0]._0_1_ = 0;
    FUN_140004d38(local_f8,puVar1,0,0xffffffffffffffff);
    uVar5 = FUN_1400a6e18();
    uVar5 = FUN_1400a5b5c(uVar5,local_68,local_f8);
    FID_conflict_operator_(local_d8,uVar5);
    if (0xf < local_50) {
      FUN_140004184(local_68[0],local_50 + 1,1);
    }
    cVar2 = FUN_140280d44(local_d8,param_2);
    if (cVar2 == '\0') {
      local_e0 = 0xf;
      local_e8 = 0;
      local_f8[0]._0_1_ = 0;
      FUN_140004d38(local_f8,local_d8,0,0xffffffffffffffff);
      iVar3 = FUN_14008c0e4(local_f8,0);
      local_a0 = 0xf;
      local_a8 = 0;
      local_b8[0] = 0;
      local_80 = 0xf;
      local_88 = 0;
      local_98[0] = 0;
      FUN_140004d38(local_98,local_d8,0,0xffffffffffffffff);
      if (local_b8 != puVar1) {
        FUN_140004d38(local_b8,puVar1,0,0xffffffffffffffff);
      }
      iVar4 = FUN_1402d3d58();
      if (iVar4 % 100 == 10) {
        DAT_14040b9f4 = DAT_14040b9f4 + (float)(int)DAT_14040b9ec;
      }
      local_78 = iVar3 != *(int *)(param_1 + 0x108);
      if (!(bool)local_78) {
        DAT_14040b9f0 = DAT_14040b9f0 - ((int)DAT_14040b9ec + (int)DAT_14040b9f4);
      }
      FUN_140284ad8(param_2,local_b8);
      FUN_140088734(local_b8);
    }
  }
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_d8);
  return;
}
