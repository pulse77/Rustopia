/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
void FUN_1400d62f8(longlong param_1,char param_2)
{
  undefined8 uVar1;
  longlong lVar2;
  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_> *pbVar3;
  bool bVar4;
  undefined1 auStack_e8 [32];
  undefined1 *local_c8;
  undefined4 local_c0;
  undefined4 local_bc;
  undefined1 local_b0 [16];
  undefined8 local_a0;
  undefined8 local_98;
  undefined8 local_90;
  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_> local_88;
  undefined7 uStack_87;
  undefined8 local_78;
  ulonglong local_70;
  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_> local_68;
  undefined7 uStack_67;
  undefined8 local_58;
  ulonglong local_50;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_48;
  undefined7 uStack_47;
  undefined8 local_38;
  ulonglong local_30;
  ulonglong local_28;
  local_90 = 0xfffffffffffffffe;
  local_28 = DAT_1403fff60 ^ (ulonglong)auStack_e8;
  local_c8 = (undefined1 *)((ulonglong)local_c8 & 0xffffffff00000000);
  bVar4 = param_2 == '\0';
  if (bVar4) {
    local_70 = 0xf;
    local_78 = 0;
    local_88 = (basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>)0x0;
    FUN_140004e60(&local_88,"audio/clatter2.wav",0x12);
    pbVar3 = &local_88;
  }
  else {
    uVar1 = FUN_1400a20d8();
    lVar2 = FUN_140278860(uVar1,0xe0a);
    local_50 = 0xf;
    local_58 = 0;
    local_68 = (basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>)0x0;
    FUN_140004d38(&local_68,lVar2 + 0xe8,0,0xffffffffffffffff);
    pbVar3 = &local_68;
  }
  local_30 = 0xf;
  local_38 = 0;
  local_48 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Assign_rv(&local_48,pbVar3)
  ;
  if (bVar4) {
    if (0xf < local_70) {
      FUN_140004184(CONCAT71(uStack_87,local_88),local_70 + 1,1);
    }
    local_70 = 0xf;
    local_78 = 0;
    local_88 = (basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>)0x0;
  }
  if (!bVar4) {
    if (0xf < local_50) {
      FUN_140004184(CONCAT71(uStack_67,local_68),local_50 + 1,1);
    }
    local_50 = 0xf;
    local_58 = 0;
    local_68 = (basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>)0x0;
  }
  local_c8 = local_b0;
  local_98 = 0xf;
  local_a0 = 0;
  local_b0[0] = 0;
  FUN_140004d38(local_b0,&local_48,0,0xffffffffffffffff);
  local_c0 = *(undefined4 *)(param_1 + 0x1230);
  local_bc = *(undefined4 *)(param_1 + 0x1234);
  uVar1 = FUN_1400a6e70();
  FUN_1401a8bf8(uVar1,&local_c0,local_b0);
  if (0xf < local_30) {
    FUN_140004184(CONCAT71(uStack_47,local_48),local_30 + 1,1);
  }
  return;
}
