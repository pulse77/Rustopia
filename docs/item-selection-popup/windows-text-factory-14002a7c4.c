/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14002a7c4(longlong param_1,undefined4 param_2,float param_3)

{
  bool bVar1;
  longlong lVar2;
  undefined4 *puVar3;
  longlong lVar4;
  undefined8 uVar5;
  bool bVar6;
  undefined1 auStack_108 [32];
  undefined4 local_e8;
  undefined8 local_e0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_d8;
  undefined7 uStack_d7;
  undefined8 local_c8;
  ulonglong local_c0;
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
  ulonglong local_58;

  local_e0 = 0xfffffffffffffffe;
  local_58 = DAT_1403fff60 ^ (ulonglong)auStack_108;
  local_e8 = 0;
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = 0;
  FUN_140004e60(&local_b8,"TextRender",10);
  lVar2 = FUN_14001e44c(param_1,&local_b8,0);
  bVar6 = true;
  if (0xf < local_a0) {
    FUN_140004184(CONCAT71(uStack_b7,local_b8),local_a0 + 1,1);
  }
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = 0;
  if (lVar2 == 0) {
    local_80 = 0xf;
    local_88 = 0;
    local_98 = 0;
    FUN_140004e60(&local_98,"TextBoxRender",0xd);
    local_e8 = 1;
    lVar2 = FUN_14001e44c(param_1,&local_98,0);
    bVar1 = true;
    if (lVar2 == 0) goto LAB_14002a943;
  }
  else {
    bVar6 = false;
    if (param_3 != 0.0) {
      local_c0 = 0xf;
      local_c8 = 0;
      local_d8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_d8,"scale2d",7);
      puVar3 = (undefined4 *)FUN_14006a64c(param_1 + 0x88,&local_d8);
      *puVar3 = 3;
      puVar3[4] = param_3;
      puVar3[5] = param_3;
      if (*(longlong *)(puVar3 + 0x10) != 0) {
        FUN_14000b018(*(longlong *)(puVar3 + 0x10),puVar3);
      }
      bVar6 = false;
      if (0xf < local_c0) {
        FUN_140004184(CONCAT71(uStack_d7,local_d8),local_c0 + 1,1);
      }
    }
LAB_14002a943:
    bVar1 = false;
  }
  if (bVar6) {
    if (0xf < local_80) {
      FUN_140004184(CONCAT71(uStack_97,local_98),local_80 + 1,1);
    }
    local_80 = 0xf;
    local_88 = 0;
    local_98 = 0;
  }
  bVar6 = false;
  if ((bVar1) && (param_3 != 0.0)) {
    local_c0 = 0xf;
    local_c8 = 0;
    local_d8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_d8,"fontScale",9);
    puVar3 = (undefined4 *)FUN_14006a64c(lVar2 + 0x48,&local_d8);
    *puVar3 = 1;
    puVar3[4] = param_3;
    if (*(longlong *)(puVar3 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(puVar3 + 0x10),puVar3);
    }
    if (0xf < local_c0) {
      FUN_140004184(CONCAT71(uStack_d7,local_d8),local_c0 + 1,1);
    }
  }
  if (lVar2 == 0) {
    local_60 = 0xf;
    local_68 = 0;
    local_78 = 0;
    FUN_140004e60(&local_78,"InputTextRender",0xf);
    local_e8 = 2;
    bVar6 = true;
    lVar2 = FUN_14001e44c(param_1,&local_78,0);
    bVar1 = true;
    if (lVar2 != 0) goto LAB_14002aa38;
  }
  bVar1 = false;
LAB_14002aa38:
  if (bVar6) {
    if (0xf < local_60) {
      FUN_140004184(CONCAT71(uStack_77,local_78),local_60 + 1,1);
    }
    local_60 = 0xf;
    local_68 = 0;
    local_78 = 0;
  }
  if ((bVar1) && (param_3 != 0.0)) {
    local_c0 = 0xf;
    local_c8 = 0;
    local_d8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_d8,"scale2d",7);
    puVar3 = (undefined4 *)FUN_14006a64c(param_1 + 0x88,&local_d8);
    *puVar3 = 3;
    puVar3[4] = param_3;
    puVar3[5] = param_3;
    if (*(longlong *)(puVar3 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(puVar3 + 0x10),puVar3);
    }
    if (0xf < local_c0) {
      FUN_140004184(CONCAT71(uStack_d7,local_d8),local_c0 + 1,1);
    }
  }
  local_c0 = 0xf;
  local_c8 = 0;
  local_d8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_d8,"LogDisplayEntity",0x10);
  lVar4 = FUN_1400a2050();
  uVar5 = FUN_14001dc6c(lVar4 + 0x908,&local_d8);
  if (0xf < local_c0) {
    FUN_140004184(CONCAT71(uStack_d7,local_d8),local_c0 + 1,1);
  }
  local_c0 = 0xf;
  local_c8 = 0;
  local_d8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  lVar4 = FUN_140020f3c(uVar5);
  if (lVar2 == 0) {
    if (lVar4 == 0) {
      return;
    }
    lVar2 = lVar4;
    if (param_3 != 0.0) {
      local_c0 = 0xf;
      local_c8 = 0;
      local_d8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_d8,"fontScale",9);
      puVar3 = (undefined4 *)FUN_14006a64c(lVar4 + 0x48,&local_d8);
      *puVar3 = 1;
      puVar3[4] = param_3;
      if (*(longlong *)(puVar3 + 0x10) != 0) {
        FUN_14000b018(*(longlong *)(puVar3 + 0x10),puVar3);
      }
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_d8);
    }
  }
  local_c0 = 0xf;
  local_c8 = 0;
  local_d8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_d8,&DAT_140326384,4);
  puVar3 = (undefined4 *)FUN_14006a64c(lVar2 + 0x48,&local_d8);
  *puVar3 = 5;
  puVar3[4] = param_2;
  if (*(longlong *)(puVar3 + 0x10) != 0) {
    FUN_14000b018(*(longlong *)(puVar3 + 0x10),puVar3);
  }
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_d8);
  return;
}
