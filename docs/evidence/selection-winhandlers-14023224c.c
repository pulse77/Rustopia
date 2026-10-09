
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14023224c(longlong param_1)

{
  ulonglong *puVar1;
  bool bVar2;
  ulonglong uVar3;
  int iVar4;
  undefined4 uVar5;
  undefined8 uVar6;
  undefined8 *puVar7;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *_Buf2;
  bool bVar8;
  ulonglong _Size;
  size_t _Size_00;
  undefined1 auStack_c8 [32];
  undefined4 local_a8;
  undefined8 local_a0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_98;
  undefined7 uStack_97;
  ulonglong local_88;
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

  local_a0 = 0xfffffffffffffffe;
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_c8;
  local_a8 = 0;
  if (DAT_14040b6a8 < 3.95157) {
    DAT_14040b6a4 = DAT_14040b6a4 - DAT_14040b6a0;
  }
  local_80 = 0xf;
  local_88 = 0;
  local_98 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004d38(&local_98,param_1 + 0x20,0,0xffffffffffffffff);
  local_60 = 0xf;
  local_68 = 0;
  local_78 = 0;
  FUN_140004e60(&local_78,&DAT_14035ef3c,4);
  uVar6 = FUN_14008dcd8(&local_58,&local_98,&local_78);
  FID_conflict_operator_(&local_98,uVar6);
  if (0xf < local_40) {
    FUN_140004184(CONCAT71(uStack_57,local_58),local_40 + 1,1);
  }
  local_40 = 0xf;
  local_48 = 0;
  local_58 = 0;
  if (0xf < local_60) {
    FUN_140004184(CONCAT71(uStack_77,local_78),local_60 + 1,1);
  }
  local_60 = 0xf;
  local_68 = 0;
  local_78 = 0;
  FUN_140004e60(&local_78,&DAT_14035ef44,4);
  uVar6 = FUN_14008ddc4(&local_58,&local_98,&local_78);
  FID_conflict_operator_(&local_98,uVar6);
  if (0xf < local_40) {
    FUN_140004184(CONCAT71(uStack_57,local_58),local_40 + 1,1);
  }
  local_40 = 0xf;
  local_48 = 0;
  local_58 = 0;
  if (0xf < local_60) {
    FUN_140004184(CONCAT71(uStack_77,local_78),local_60 + 1,1);
  }
  uVar3 = DAT_1403feb80;
  DAT_14040b6a4 = DAT_14040b6a4 + 0x34;
  _Buf2 = &local_98;
  if (0xf < local_80) {
    _Buf2 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
            CONCAT71(uStack_97,local_98);
  }
  puVar7 = &DAT_1403feb70;
  if (0xf < DAT_1403feb88) {
    puVar7 = DAT_1403feb70;
  }
  _Size = local_88;
  if (DAT_1403feb80 < local_88) {
    _Size = DAT_1403feb80;
  }
  if ((((_Size != 0) && (iVar4 = memcmp(puVar7,_Buf2,_Size), iVar4 != 0)) || (uVar3 < local_88)) ||
     (local_88 < uVar3)) {
    local_60 = 0xf;
    local_68 = 0;
    local_78 = 0;
    FUN_140004e60(&local_78,"Checking.....",0xd);
    FUN_14002ed78(DAT_14040b6b8,&local_78);
    if (0xf < local_60) {
      FUN_140004184(CONCAT71(uStack_77,local_78),local_60 + 1,1);
    }
    bVar2 = true;
    bVar8 = false;
    if (local_88 != 0) {
      puVar7 = (undefined8 *)FUN_14008c280(&local_58,&local_98);
      puVar1 = puVar7 + 2;
      if (0xf < (ulonglong)puVar7[3]) {
        puVar7 = (undefined8 *)*puVar7;
      }
      _Size_00 = 5;
      if (*puVar1 < 5) {
        _Size_00 = *puVar1;
      }
      if (((_Size_00 != 0) && (iVar4 = memcmp(puVar7,"start",_Size_00), iVar4 != 0)) ||
         (bVar8 = true, *puVar1 != 5)) {
        bVar8 = bVar2;
        bVar2 = false;
      }
    }
    if ((bVar8) && (0xf < local_40)) {
      FUN_140004184(CONCAT71(uStack_57,local_58),local_40 + 1,1);
    }
    FUN_140004d38(&DAT_1403feb90,&local_98,0,0xffffffffffffffff);
    if (bVar2) {
      DAT_14040b6a8 = DAT_14040b6a8 + 2.0;
      local_40 = 0xf;
      local_48 = 0;
      local_58 = 0;
      FUN_140004d38(&local_58,&local_98,0,0xffffffffffffffff);
      FUN_140232808(&local_58,0xffffffff);
    }
    else {
      DAT_14040b6a8 = DAT_14040b6a8 + 0.0;
      uVar6 = FUN_1400a2050();
      uVar5 = FUN_1400077e8(uVar6);
      iVar4 = FUN_140008a88(uVar5);
      DAT_14040b6b0 = iVar4 + 2000;
    }
  }
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_98);
  return;
}
