/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_14009584c(longlong *param_1,char *param_2)

{
  longlong *plVar1;
  ulonglong uVar2;
  ulonglong uVar3;
  undefined1 auStack_b8 [32];
  undefined8 local_98;
  undefined1 local_90 [24];
  undefined1 local_78;
  undefined7 uStack_77;
  undefined8 local_68;
  ulonglong local_60;
  undefined1 local_58;
  undefined7 uStack_57;
  undefined8 local_48;
  ulonglong local_40;
  ulonglong local_38;
  
  local_98 = 0xfffffffffffffffe;
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_b8;
  local_40 = 0xf;
  uVar2 = 0;
  local_48 = 0;
  local_58 = 0;
  FUN_140004e60(&local_58,&DAT_140332860);
  local_60 = 0xf;
  local_68 = 0;
  local_78 = 0;
  uVar3 = uVar2;
  if (*param_2 != '\0') {
    uVar3 = 0xffffffffffffffff;
    do {
      uVar3 = uVar3 + 1;
    } while (param_2[uVar3] != '\0');
  }
  FUN_140004e60(&local_78,param_2,uVar3);
  plVar1 = (longlong *)FUN_14008d238(local_90,&local_78,&local_58);
  if (param_1 != plVar1) {
    FUN_14000bc94(param_1);
    *param_1 = *plVar1;
    param_1[1] = plVar1[1];
    param_1[2] = plVar1[2];
    *plVar1 = 0;
    plVar1[1] = 0;
    plVar1[2] = 0;
  }
  FUN_14000bc94(local_90);
  if (0xf < local_60) {
    FUN_140004184(CONCAT71(uStack_77,local_78),local_60 + 1,1);
  }
  local_60 = 0xf;
  local_68 = 0;
  local_78 = 0;
  if (0xf < local_40) {
    FUN_140004184(CONCAT71(uStack_57,local_58),local_40 + 1,1);
  }
  if (param_1[1] - *param_1 >> 5 != 0) {
    do {
      local_40 = 0xf;
      local_48 = 0;
      local_58 = 0;
      FUN_140004e60(&local_58,&DAT_140332862,0);
      local_60 = 0xf;
      local_68 = 0;
      local_78 = 0;
      FUN_140004e60(&local_78,&DAT_140332864,1);
      FUN_140092394(&local_78,&local_58);
      if (0xf < local_60) {
        FUN_140004184(CONCAT71(uStack_77,local_78),local_60 + 1);
      }
      local_60 = 0xf;
      local_68 = 0;
      local_78 = 0;
      if (0xf < local_40) {
        FUN_140004184(CONCAT71(uStack_57,local_58),local_40 + 1);
      }
      uVar2 = (ulonglong)((int)uVar2 + 1);
    } while (uVar2 < (ulonglong)(param_1[1] - *param_1 >> 5));
  }
  return 1;
}
