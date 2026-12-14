/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140025f74(longlong param_1,char param_2,undefined4 param_3,undefined4 param_4,
                  undefined4 param_5,undefined4 param_6)

{
  undefined4 *puVar1;
  longlong *plVar2;
  undefined1 auStack_138 [32];
  undefined4 local_118;
  undefined4 local_110;
  undefined4 local_108;
  undefined4 local_100;
  undefined4 local_f8;
  undefined4 local_e8;
  undefined4 local_e4;
  undefined8 local_e0;
  undefined1 local_d8;
  undefined7 uStack_d7;
  undefined8 local_c8;
  ulonglong local_c0;
  undefined1 local_b8;
  undefined7 uStack_b7;
  undefined8 local_a8;
  ulonglong local_a0;
  undefined4 local_98 [4];
  undefined4 local_88;
  undefined1 local_78;
  undefined8 local_68;
  undefined8 local_60;
  undefined8 local_58;
  ulonglong local_48;

  local_e0 = 0xfffffffffffffffe;
  local_48 = DAT_1403fff60 ^ (ulonglong)auStack_138;
  local_c0 = 0xf;
  local_c8 = 0;
  local_d8 = 0;
  local_e8 = param_4;
  local_e4 = param_3;
  FUN_140004e60(&local_d8,"alpha",5);
  puVar1 = (undefined4 *)FUN_14006a64c(param_1 + 0x88,&local_d8);
  *puVar1 = 1;
  puVar1[4] = 0;
  if (*(longlong *)(puVar1 + 0x10) != 0) {
    FUN_14000b018(*(longlong *)(puVar1 + 0x10),puVar1);
  }
  if (0xf < local_c0) {
    FUN_140004184(CONCAT71(uStack_d7,local_d8),local_c0 + 1,1);
  }
  local_60 = 0xf;
  local_68 = 0;
  local_78 = 0;
  local_58 = 0;
  local_98[0] = 1;
  local_88 = param_5;
  local_c0 = 0xf;
  local_c8 = 0;
  local_d8 = 0;
  FUN_140004e60(&local_d8,"alpha",5);
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = 0;
  FUN_140004e60(&local_b8,&DAT_14032540a,0);
  local_f8 = param_6;
  local_100 = 0;
  local_108 = 1;
  local_110 = local_e8;
  local_118 = param_3;
  FUN_1400306a0(param_1,&local_b8,&local_d8,local_98);
  if (0xf < local_a0) {
    FUN_140004184(CONCAT71(uStack_b7,local_b8),local_a0 + 1,1);
  }
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = 0;
  if (0xf < local_c0) {
    FUN_140004184(CONCAT71(uStack_d7,local_d8),local_c0 + 1,1);
  }
  local_c0 = 0xf;
  local_c8 = 0;
  local_d8 = 0;
  FUN_1400983f0(local_98);
  if ((param_2 != '\0') &&
     (plVar2 = (longlong *)**(longlong **)(param_1 + 0x68), plVar2 != *(longlong **)(param_1 + 0x68)
     )) {
    do {
      local_110 = param_6;
      local_118 = param_5;
      FUN_140025f74(plVar2[2],param_2,local_e4,local_e8);
      plVar2 = (longlong *)*plVar2;
    } while (plVar2 != (longlong *)*(longlong *)(param_1 + 0x68));
  }
  return;
}
