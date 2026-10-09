
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Removing unreachable block (ram,0x0001400a5daf) */

basic_string<char,std::char_traits<char>,std::allocator<char>_> *
FUN_1400a5b5c(undefined8 param_1,
             basic_string<char,std::char_traits<char>,std::allocator<char>_> *param_2,
             basic_string<char,std::char_traits<char>,std::allocator<char>_> *param_3)

{
  char cVar1;
  int iVar2;
  undefined8 uVar3;
  undefined8 uVar4;
  undefined1 auStack_168 [40];
  undefined4 local_140;
  undefined8 local_138;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_130;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_128;
  undefined7 uStack_127;
  undefined8 local_118;
  ulonglong local_110;
  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_> local_108;
  undefined7 uStack_107;
  undefined8 local_f8;
  ulonglong local_f0;
  undefined1 local_e8;
  undefined7 uStack_e7;
  undefined8 local_d8;
  ulonglong local_d0;
  undefined1 local_c8;
  undefined7 uStack_c7;
  longlong local_b8;
  ulonglong local_b0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_a8;
  undefined7 uStack_a7;
  undefined8 local_98;
  ulonglong local_90;
  undefined1 local_88;
  undefined7 uStack_87;
  undefined8 local_78;
  ulonglong local_70;
  undefined1 local_68;
  undefined7 uStack_67;
  undefined8 local_58;
  ulonglong local_50;
  ulonglong local_48;

  local_138 = 0xfffffffffffffffe;
  local_48 = DAT_1403fff60 ^ (ulonglong)auStack_168;
  local_140 = 0;
  DAT_14040a728 = DAT_14040a728 + 42547.4;
  cVar1 = *(char *)(DAT_14040a730 + 0x1331);
  local_130 = param_3;
  FUN_14001a980(param_3,"_beta",0,5);
  if (cVar1 != '\0') {
    DAT_14040a724 = DAT_14040a724 - ((int)DAT_14040a720 + (int)DAT_14040a728);
    local_d0 = 0xf;
    local_d8 = 0;
    local_e8 = 0;
    FUN_140004d38(&local_e8,param_3,0,0xffffffffffffffff);
    FUN_14008e198(&local_c8,&local_e8);
    iVar2 = FUN_1402d3d58();
    if (iVar2 % 100 == 0x1f) {
      DAT_14040a728 = DAT_14040a728 + (float)(int)DAT_14040a720;
    }
    if (local_b8 != 0) {
      FUN_1400319d0(param_3,&local_88,0,(*(longlong *)(param_3 + 0x10) - local_b8) + -1);
      uVar3 = FUN_14009fa60(&local_128);
      uVar3 = FUN_140056bb0(&local_a8,uVar3,&local_88);
      uVar3 = FUN_1400313b0(&local_68,uVar3,"_beta");
      uVar3 = FUN_1400313b0(&local_e8,uVar3,&DAT_140334d7c);
      FUN_140056bb0(&local_108,uVar3,&local_c8);
      if (0xf < local_d0) {
        FUN_140004184(CONCAT71(uStack_e7,local_e8),local_d0 + 1,1);
      }
      local_d0 = 0xf;
      local_d8 = 0;
      local_e8 = 0;
      if (0xf < local_50) {
        FUN_140004184(CONCAT71(uStack_67,local_68),local_50 + 1,1);
      }
      local_50 = 0xf;
      local_58 = 0;
      local_68 = 0;
      if (0xf < local_90) {
        FUN_140004184(CONCAT71(uStack_a7,local_a8),local_90 + 1,1);
      }
      local_90 = 0xf;
      local_98 = 0;
      local_a8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      if (0xf < local_110) {
        FUN_140004184(CONCAT71(uStack_127,local_128),local_110 + 1,1);
      }
      local_110 = 0xf;
      local_118 = 0;
      local_128 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      cVar1 = FUN_14009210c(&local_108);
      if (cVar1 != '\0') {
        *(undefined8 *)(param_2 + 0x18) = 0xf;
        *(undefined8 *)(param_2 + 0x10) = 0;
        *param_2 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Assign_rv
                  (param_2,&local_108);
        if (0xf < local_f0) {
          FUN_140004184(CONCAT71(uStack_107,local_108),local_f0 + 1,1);
        }
        local_f0 = 0xf;
        local_f8 = 0;
        local_108 = (basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>)
                    0x0;
        if (0xf < local_70) {
          FUN_140004184(CONCAT71(uStack_87,local_88),local_70 + 1,1);
        }
        local_70 = 0xf;
        local_78 = 0;
        local_88 = 0;
        if (0xf < local_b0) {
          FUN_140004184(CONCAT71(uStack_c7,local_c8),local_b0 + 1,1);
        }
        local_b0 = 0xf;
        local_b8 = 0;
        local_c8 = 0;
        if (0xf < *(ulonglong *)(param_3 + 0x18)) {
          FUN_140004184(*(undefined8 *)param_3,*(ulonglong *)(param_3 + 0x18) + 1,1);
        }
        *(undefined8 *)(param_3 + 0x18) = 0xf;
        *(undefined8 *)(param_3 + 0x10) = 0;
        if (0xf < *(ulonglong *)(param_3 + 0x18)) {
          param_3 = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)param_3;
        }
        *param_3 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        return param_2;
      }
      if (0xf < local_f0) {
        FUN_140004184(CONCAT71(uStack_107,local_108),local_f0 + 1,1);
      }
      local_f0 = 0xf;
      local_f8 = 0;
      local_108 = (basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>)0x0;
      if (0xf < local_70) {
        FUN_140004184(CONCAT71(uStack_87,local_88),local_70 + 1,1);
      }
    }
    if (0xf < local_b0) {
      FUN_140004184(CONCAT71(uStack_c7,local_c8),local_b0 + 1,1);
    }
  }
  local_110 = 0xf;
  local_118 = 0;
  local_128 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004d38(&local_128,param_3,0,0xffffffffffffffff);
  uVar3 = FUN_1400a5a88(param_1,&local_a8,&local_128);
  cVar1 = FUN_14009210c(uVar3);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_a8);
  if (cVar1 == '\0') {
    uVar3 = FUN_1400936a0(&local_a8,param_3);
    uVar4 = FUN_14009fa60(&local_128);
    FUN_14006b57c(param_2,uVar4,uVar3);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_128);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_a8);
  }
  else {
    local_110 = 0xf;
    local_118 = 0;
    local_128 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004d38(&local_128,param_3,0,0xffffffffffffffff);
    FUN_1400a5a88(param_1,param_2,&local_128);
  }
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(param_3);
  return param_2;
}
