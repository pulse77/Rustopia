/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Removing unreachable block (ram,0x0001401e3668) */

void FUN_1401e34a4(undefined8 param_1,undefined8 *param_2)

{
  longlong lVar1;
  undefined8 uVar2;
  undefined1 auStack_c8 [32];
  undefined8 local_a8;
  undefined8 *local_a0;
  undefined1 local_98;
  undefined7 uStack_97;
  undefined8 local_88;
  ulonglong local_80;
  undefined1 local_78;
  undefined7 uStack_77;
  undefined8 local_68;
  ulonglong local_60;
  undefined8 local_58 [3];
  ulonglong local_40;
  ulonglong local_38;
  
  local_a8 = 0xfffffffffffffffe;
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_c8;
  DAT_14040b498 = DAT_14040b498 + 189918.0;
  local_80 = 0xf;
  local_88 = 0;
  local_98 = 0;
  local_a0 = param_2;
  FUN_140004e60(&local_98,"scroll_child",0xc);
  lVar1 = FUN_14001dc6c(param_1,&local_98);
  if (0xf < local_80) {
    FUN_140004184(CONCAT71(uStack_97,local_98),local_80 + 1,1);
  }
  local_80 = 0xf;
  local_88 = 0;
  local_98 = 0;
  if (lVar1 == 0) {
    DAT_14040b494 = DAT_14040b494 - ((int)DAT_14040b490 + (int)DAT_14040b498);
  }
  else {
    local_60 = 0xf;
    local_68 = 0;
    local_78 = 0;
    FUN_140004e60(&local_78,"embed_data",10);
    lVar1 = FUN_14006a64c(lVar1 + 0x88,&local_78);
    if (0xf < local_60) {
      FUN_140004184(CONCAT71(uStack_77,local_78),local_60 + 1,1);
    }
    local_60 = 0xf;
    local_68 = 0;
    local_78 = 0;
    uVar2 = FUN_140057bcc(local_58,lVar1 + 0x20,param_2);
    uVar2 = FUN_1400313b0(&local_98,uVar2,&DAT_140352e64);
    FUN_1400985f0(lVar1,uVar2);
    if (0xf < local_80) {
      FUN_140004184(CONCAT71(uStack_97,local_98),local_80 + 1,1);
    }
    local_80 = 0xf;
    local_88 = 0;
    local_98 = 0;
    if (0xf < local_40) {
      FUN_140004184(local_58[0],local_40 + 1,1);
    }
  }
  if (0xf < (ulonglong)param_2[3]) {
    FUN_140004184(*param_2,param_2[3] + 1,1);
  }
  param_2[3] = 0xf;
  param_2[2] = 0;
  *(undefined1 *)param_2 = 0;
  return;
}
