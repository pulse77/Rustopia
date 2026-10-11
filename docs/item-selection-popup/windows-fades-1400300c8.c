/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400300c8(undefined8 param_1,undefined4 param_2)

{
  longlong lVar1;
  undefined4 *puVar2;
  uint uVar3;
  bool bVar4;
  undefined1 auStack_e8 [32];
  uint local_c8;
  undefined8 local_c0;
  undefined1 local_b8;
  undefined7 uStack_b7;
  undefined8 local_a8;
  ulonglong local_a0;
  undefined1 local_98;
  undefined7 uStack_97;
  undefined8 local_88;
  ulonglong local_80;
  undefined1 local_78;
  undefined7 uStack_77;
  undefined8 local_68;
  ulonglong local_60;
  undefined1 local_58;
  undefined7 uStack_57;
  undefined8 local_48;
  ulonglong local_40;
  ulonglong local_38;

  local_c0 = 0xfffffffffffffffe;
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_e8;
  local_c8 = 0;
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = 0;
  FUN_140004e60(&local_b8,"TextRender",10);
  lVar1 = FUN_14001e44c(param_1,&local_b8,0);
  if (0xf < local_a0) {
    FUN_140004184(CONCAT71(uStack_b7,local_b8),local_a0 + 1,1);
  }
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = 0;
  bVar4 = lVar1 == 0;
  if (bVar4) {
    local_80 = 0xf;
    local_88 = 0;
    local_98 = 0;
    FUN_140004e60(&local_98,"TextBoxRender",0xd);
    local_c8 = 1;
    lVar1 = FUN_14001e44c(param_1,&local_98,0);
  }
  uVar3 = (uint)bVar4;
  if (bVar4) {
    uVar3 = 0;
    if (0xf < local_80) {
      FUN_140004184(CONCAT71(uStack_97,local_98),local_80 + 1,1);
    }
    local_80 = 0xf;
    local_88 = 0;
    local_98 = 0;
  }
  if (lVar1 == 0) {
    lVar1 = FUN_140020f3c(param_1);
    if (lVar1 == 0) {
      local_60 = 0xf;
      local_68 = 0;
      local_78 = 0;
      FUN_140004e60(&local_78,"InputTextRender",0xf);
      uVar3 = uVar3 | 2;
      local_c8 = uVar3;
      lVar1 = FUN_14001e44c(param_1,&local_78,0);
    }
  }
  if ((uVar3 & 2) != 0) {
    if (0xf < local_60) {
      FUN_140004184(CONCAT71(uStack_77,local_78),local_60 + 1,1);
    }
    local_60 = 0xf;
    local_68 = 0;
    local_78 = 0;
  }
  if (lVar1 != 0) {
    local_40 = 0xf;
    local_48 = 0;
    local_58 = 0;
    FUN_140004e60(&local_58,"shadowColor",0xb);
    puVar2 = (undefined4 *)FUN_14006a64c(lVar1 + 0x48,&local_58);
    *puVar2 = 5;
    puVar2[4] = param_2;
    if (*(longlong *)(puVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(puVar2 + 0x10),puVar2);
    }
    if (0xf < local_40) {
      FUN_140004184(CONCAT71(uStack_57,local_58),local_40 + 1,1);
    }
  }
  return;
}
