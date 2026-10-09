
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140232b2c(longlong param_1)

{
  int *piVar1;
  ulonglong *puVar2;
  char cVar3;
  uint uVar4;
  int iVar5;
  undefined4 uVar6;
  undefined8 uVar7;
  undefined8 *puVar8;
  longlong lVar9;
  undefined8 uVar10;
  longlong lVar11;
  ulonglong uVar12;
  size_t sVar13;
  undefined1 auStack_138 [32];
  undefined8 local_118;
  undefined4 local_110;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_108;
  undefined8 local_100;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_f8;
  undefined7 uStack_f7;
  undefined8 local_e8;
  ulonglong local_e0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_d8;
  undefined7 uStack_d7;
  undefined8 local_c8;
  ulonglong local_c0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_b8;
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
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_58 [32];
  ulonglong local_38;

  local_100 = 0xfffffffffffffffe;
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_138;
  piVar1 = (int *)(param_1 + 0x48);
  if (*piVar1 == 0) {
    *piVar1 = 6;
    *(undefined8 *)(param_1 + 0x50) = 0;
    if (*(longlong *)(param_1 + 0x88) != 0) {
      FUN_14000b018(*(longlong *)(param_1 + 0x88),piVar1);
    }
  }
  lVar11 = *(longlong *)(param_1 + 0x50);
  uVar7 = FUN_140008a50();
  FUN_14001e8e0(uVar7,0);
  puVar8 = (undefined8 *)FUN_140020554(lVar11,&local_f8);
  puVar2 = puVar8 + 2;
  if (0xf < (ulonglong)puVar8[3]) {
    puVar8 = (undefined8 *)*puVar8;
  }
  sVar13 = 5;
  if (*puVar2 < 5) {
    sVar13 = *puVar2;
  }
  if ((sVar13 == 0) || (uVar4 = memcmp(puVar8,"Start",sVar13), uVar4 == 0)) {
    if (*puVar2 < 5) {
      uVar4 = 0xffffffff;
    }
    else {
      uVar4 = (uint)(5 < *puVar2);
    }
  }
  if (0xf < local_e0) {
    FUN_140004184(CONCAT71(uStack_f7,local_f8),local_e0 + 1,1);
  }
  if (uVar4 != 0) {
    puVar8 = (undefined8 *)FUN_140020554(lVar11,&local_f8);
    puVar2 = puVar8 + 2;
    if (0xf < (ulonglong)puVar8[3]) {
      puVar8 = (undefined8 *)*puVar8;
    }
    sVar13 = 4;
    if (*puVar2 < 4) {
      sVar13 = *puVar2;
    }
    if ((sVar13 == 0) || (uVar4 = memcmp(puVar8,&DAT_14035f068,sVar13), uVar4 == 0)) {
      if (*puVar2 < 4) {
        uVar4 = 0xffffffff;
      }
      else {
        uVar4 = (uint)(4 < *puVar2);
      }
    }
    if (0xf < local_e0) {
      FUN_140004184(CONCAT71(uStack_f7,local_f8),local_e0 + 1,1);
    }
    if (uVar4 == 0) {
      FUN_1400239c8(*(undefined8 *)(lVar11 + 0x118),1);
      iVar5 = FUN_1402d3d58();
      if (iVar5 % 100 == 0x47) {
        DAT_14040b6a8 = DAT_14040b6a8 + (float)(int)DAT_14040b6a0;
      }
      FUN_140024664(*(undefined8 *)(lVar11 + 0x118),0,500,0);
      local_e0 = 0xf;
      local_e8 = 0;
      local_f8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_f8,"WorldSelectDeleting",0x13);
      FUN_14001da1c(lVar11,&local_f8);
      local_e0 = 0xf;
      local_e8 = 0;
      local_f8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_f8,"OnDelete",8);
      uVar7 = *(undefined8 *)(lVar11 + 0x118);
      uVar6 = FUN_1400068b8();
      uVar10 = FUN_1400a2098();
      local_118 = 0;
      local_110 = uVar6;
      FUN_14006791c(uVar10,uVar7,500,&local_f8);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_f8);
      lVar11 = FUN_1400a6e18();
      FUN_1401c5ae4(*(undefined8 *)(lVar11 + 0x1010));
      DAT_14040b6a4 = DAT_14040b6a4 - ((int)DAT_14040b6a0 + (int)DAT_14040b6a8);
      FUN_14020a848();
      uVar7 = FUN_1400a6e70();
      FUN_1401ab72c(uVar7);
      DAT_14040b6a8 = DAT_14040b6a8 + 279673.0;
      uVar7 = FUN_1400a6e70();
      FUN_1401a5abc(uVar7,0);
      uVar7 = FUN_1400a6e70();
      FUN_1401a97ac(uVar7);
      local_e0 = 0xf;
      local_e8 = 0;
      local_f8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_f8,&DAT_14035eb74,3);
      uVar7 = FUN_140008a50();
      uVar7 = FUN_14001dc6c(uVar7,&local_f8);
      FUN_14020d42c(uVar7);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_f8);
      local_108 = &local_f8;
      local_e0 = 0xf;
      local_e8 = 0;
      local_f8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_f8,"audio/mp3/theme.mp3",0x13);
      uVar7 = FUN_1400a2098();
      local_118 = CONCAT44(local_118._4_4_,1);
      FUN_140067458(uVar7,0x31,&local_f8,200);
    }
    else {
      local_e0 = 0xf;
      local_e8 = 0;
      local_f8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_f8,"name_input_box");
      uVar7 = FUN_140008a50();
      uVar7 = FUN_14001dc6c(uVar7,&local_f8);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_f8);
      DAT_14040b6a4 = DAT_14040b6a4 - ((int)DAT_14040b6a0 + (int)DAT_14040b6a8);
      FUN_140020554(lVar11);
      local_c8 = 0;
      local_c0 = 0;
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_d8,false,0)
      ;
      FUN_140004e60(&local_d8);
      local_a8 = 0;
      local_a0 = 0;
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_b8,false,0)
      ;
      FUN_140004e60(&local_b8,"button|",7);
      FUN_140092394(&local_b8,&local_d8);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_b8);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_d8);
      lVar9 = FUN_14001a980(local_58,&DAT_14035ebc4,0,1);
      if (lVar9 == -1) {
        FUN_14002ed78(uVar7);
        local_e8 = 0;
        local_e0 = 0;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                  (&local_f8,false,0);
        FUN_140004e60(&local_f8,"Start");
        uVar7 = FUN_140008a50();
        uVar7 = FUN_14001dc6c(uVar7);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_f8);
        cVar3 = FUN_14002e84c(uVar7);
        if (cVar3 == '\0') {
          local_e8 = 0;
          local_e0 = 0;
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                    (&local_f8,false,0);
          FUN_140004d38(&local_f8,local_58,0,0xffffffffffffffff);
          FUN_1402328fc(lVar11,&local_f8);
        }
      }
      else {
        DAT_14040b6a4 = DAT_14040b6a4 + 1;
        local_e8 = 0;
        local_e0 = 0;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                  (&local_f8,false,0);
        FUN_140004d38(&local_f8,local_58,0,0xffffffffffffffff);
        FUN_140232a04(lVar11,&local_f8);
      }
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_58);
    }
    return;
  }
  uVar12 = 0xf;
  local_c8 = 0;
  local_d8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  local_c0 = uVar12;
  FUN_140004e60(&local_d8,&DAT_14035f060,4);
  local_68 = 0;
  local_78 = 0;
  local_60 = uVar12;
  FUN_140004e60(&local_78,"InputTextRender",0xf);
  local_88 = 0;
  local_98 = 0;
  local_80 = uVar12;
  FUN_140004e60(&local_98,"name_input_box",0xe);
  uVar7 = FUN_140008a50();
  uVar7 = FUN_14001dc6c(uVar7,&local_98);
  lVar9 = FUN_14001e44c(uVar7,&local_78,0);
  lVar9 = FUN_14006a64c(lVar9 + 0x48,&local_d8);
  local_a8 = 0;
  local_b8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  local_a0 = uVar12;
  FUN_140004d38(&local_b8,lVar9 + 0x20,0,0xffffffffffffffff);
  if (0xf < local_80) {
    FUN_140004184(CONCAT71(uStack_97,local_98),local_80 + 1,1);
  }
  local_88 = 0;
  local_98 = 0;
  local_80 = uVar12;
  if (0xf < local_60) {
    FUN_140004184(CONCAT71(uStack_77,local_78),local_60 + 1,1);
  }
  local_68 = 0;
  local_78 = 0;
  local_60 = uVar12;
  if (0xf < local_c0) {
    FUN_140004184(CONCAT71(uStack_d7,local_d8),local_c0 + 1,1);
  }
  local_c8 = 0;
  local_d8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  local_e8 = 0;
  local_f8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  local_e0 = uVar12;
  local_c0 = uVar12;
  FUN_140004d38(&local_f8,&local_b8,0,0xffffffffffffffff);
  FUN_1402328fc(lVar11,&local_f8);
  if (local_a0 < 0x10) {
    return;
  }
  FUN_140004184(CONCAT71(uStack_b7,local_b8),local_a0 + 1,1);
  return;
}
