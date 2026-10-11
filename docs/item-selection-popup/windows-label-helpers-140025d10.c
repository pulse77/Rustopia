/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140025d10(longlong param_1,char param_2,undefined4 param_3,undefined4 param_4,
                  undefined4 param_5)

{
  longlong *plVar1;
  undefined1 auStack_128 [32];
  undefined4 local_108;
  undefined4 local_100;
  undefined4 local_f8;
  undefined4 local_f0;
  undefined4 local_e8;
  undefined4 local_d8;
  undefined4 local_d4;
  undefined8 local_d0;
  undefined1 local_c8;
  undefined7 uStack_c7;
  undefined8 local_b8;
  ulonglong local_b0;
  undefined1 local_a8;
  undefined7 uStack_a7;
  undefined8 local_98;
  ulonglong local_90;
  undefined4 local_88 [4];
  undefined4 local_78;
  undefined1 local_68;
  undefined8 local_58;
  undefined8 local_50;
  undefined8 local_48;
  ulonglong local_38;

  local_d0 = 0xfffffffffffffffe;
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_128;
  local_50 = 0xf;
  local_58 = 0;
  local_68 = 0;
  local_48 = 0;
  local_88[0] = 1;
  local_78 = 0;
  local_90 = 0xf;
  local_98 = 0;
  local_a8 = 0;
  local_d8 = param_4;
  local_d4 = param_3;
  FUN_140004e60(&local_a8,"alpha",5);
  local_b0 = 0xf;
  local_b8 = 0;
  local_c8 = 0;
  FUN_140004e60(&local_c8,&DAT_1403253db,0);
  local_e8 = param_5;
  local_f0 = 0;
  local_f8 = 1;
  local_100 = local_d8;
  local_108 = param_3;
  FUN_1400306a0(param_1,&local_c8,&local_a8,local_88);
  if (0xf < local_b0) {
    FUN_140004184(CONCAT71(uStack_c7,local_c8),local_b0 + 1,1);
  }
  local_b0 = 0xf;
  local_b8 = 0;
  local_c8 = 0;
  if (0xf < local_90) {
    FUN_140004184(CONCAT71(uStack_a7,local_a8),local_90 + 1,1);
  }
  local_90 = 0xf;
  local_98 = 0;
  local_a8 = 0;
  FUN_1400983f0(local_88);
  if ((param_2 != '\0') &&
     (plVar1 = (longlong *)**(longlong **)(param_1 + 0x68), plVar1 != *(longlong **)(param_1 + 0x68)
     )) {
    do {
      local_108 = param_5;
      FUN_140025d10(plVar1[2],param_2,local_d4,local_d8);
      plVar1 = (longlong *)*plVar1;
    } while (plVar1 != (longlong *)*(longlong *)(param_1 + 0x68));
  }
  return;
}
