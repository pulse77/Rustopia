/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

longlong FUN_1400306a0(longlong param_1,longlong param_2,undefined8 param_3,undefined8 param_4,
                      undefined4 param_5,int param_6,undefined4 param_7,undefined4 param_8,
                      undefined4 param_9)

{
  longlong lVar1;
  longlong lVar2;
  undefined8 uVar3;
  undefined4 *puVar4;
  undefined1 auStack_108 [32];
  undefined4 *local_e8;
  undefined4 local_e0;
  void *local_d8;
  undefined8 local_d0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_c8;
  undefined7 uStack_c7;
  undefined8 local_b8;
  ulonglong local_b0;
  undefined4 local_a8 [4];
  undefined4 local_98;
  undefined1 local_88;
  undefined8 local_78;
  undefined8 local_70;
  undefined8 local_68;
  ulonglong local_58;

  local_d0 = 0xfffffffffffffffe;
  local_58 = DAT_1403fff60 ^ (ulonglong)auStack_108;
  lVar1 = FUN_14006a6c8(param_1 + 0x88,param_3);
  uVar3 = 0;
  lVar2 = 0;
  if (lVar1 != 0) {
    if ((*(longlong *)(param_2 + 0x10) == 0) ||
       (lVar2 = FUN_14001e44c(param_1,param_2,0), lVar2 == 0)) {
      local_d8 = operator_new(0x188);
      if (local_d8 != (void *)0x0) {
        uVar3 = FUN_140039528(local_d8);
      }
      lVar2 = FUN_14001e3b0(param_1,uVar3);
      if (*(longlong *)(param_2 + 0x10) != 0) {
        local_b0 = 0xf;
        local_b8 = 0;
        local_c8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004d38(&local_c8,param_2,0,0xffffffffffffffff);
        FUN_140019ecc(lVar2,&local_c8);
      }
    }
    local_b0 = 0xf;
    local_b8 = 0;
    local_c8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_c8,"var_name",8);
    lVar1 = lVar2 + 0x48;
    uVar3 = FUN_14006a64c(lVar1,&local_c8);
    FUN_1400985f0(uVar3,param_3);
    if (0xf < local_b0) {
      FUN_140004184(CONCAT71(uStack_c7,local_c8),local_b0 + 1,1);
    }
    local_b0 = 0xf;
    local_b8 = 0;
    local_c8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_c8,"timingSystem",0xc);
    puVar4 = (undefined4 *)FUN_14006a64c(lVar1,&local_c8);
    *puVar4 = 5;
    puVar4[4] = param_9;
    if (*(longlong *)(puVar4 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(puVar4 + 0x10),puVar4);
    }
    if (0xf < local_b0) {
      FUN_140004184(CONCAT71(uStack_c7,local_c8),local_b0 + 1,1);
    }
    local_b0 = 0xf;
    local_b8 = 0;
    local_c8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_c8,"target",6);
    uVar3 = FUN_14006a64c(lVar1,&local_c8);
    FUN_1400984d8(uVar3,param_4);
    if (0xf < local_b0) {
      FUN_140004184(CONCAT71(uStack_c7,local_c8),local_b0 + 1,1);
    }
    local_b0 = 0xf;
    local_b8 = 0;
    local_c8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_c8,"interpolation",0xd);
    puVar4 = (undefined4 *)FUN_14006a64c(lVar1,&local_c8);
    *puVar4 = 5;
    puVar4[4] = param_7;
    if (*(longlong *)(puVar4 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(puVar4 + 0x10),puVar4);
    }
    if (0xf < local_b0) {
      FUN_140004184(CONCAT71(uStack_c7,local_c8),local_b0 + 1,1);
    }
    local_b0 = 0xf;
    local_b8 = 0;
    local_c8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_c8,"on_finish",9);
    puVar4 = (undefined4 *)FUN_14006a64c(lVar1,&local_c8);
    *puVar4 = 5;
    puVar4[4] = param_8;
    if (*(longlong *)(puVar4 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(puVar4 + 0x10),puVar4);
    }
    if (0xf < local_b0) {
      FUN_140004184(CONCAT71(uStack_c7,local_c8),local_b0 + 1,1);
    }
    local_b8 = 0;
    local_c8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    local_b0 = 0xf;
    if (param_6 == 0) {
      FUN_140004e60(&local_c8,"duration_ms",0xb);
      puVar4 = (undefined4 *)FUN_14006a64c(lVar1,&local_c8);
      *puVar4 = 5;
      puVar4[4] = param_5;
      if (*(longlong *)(puVar4 + 0x10) != 0) {
        FUN_14000b018(*(longlong *)(puVar4 + 0x10),puVar4);
      }
      if (0xf < local_b0) {
        FUN_140004184(CONCAT71(uStack_c7,local_c8),local_b0 + 1,1);
      }
    }
    else {
      FUN_140004e60(&local_c8,"duration_ms",0xb);
      local_70 = 0xf;
      local_78 = 0;
      local_88 = 0;
      local_68 = 0;
      local_a8[0] = 5;
      local_98 = param_5;
      uVar3 = FUN_1400a2098();
      local_e0 = param_9;
      local_e8 = local_a8;
      FUN_140067744(uVar3,lVar2,param_6,&local_c8);
      FUN_1400983f0(local_a8);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_c8);
    }
  }
  return lVar2;
}
