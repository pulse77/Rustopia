
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140231bec(basic_string<char,std::char_traits<char>,std::allocator<char>_> *param_1,
                  int param_2)

{
  ulonglong *puVar1;
  bool bVar2;
  uint uVar3;
  undefined8 uVar4;
  longlong lVar5;
  undefined8 *_Buf1;
  undefined4 *puVar6;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar7;
  longlong lVar8;
  size_t _Size;
  undefined4 uVar9;
  undefined4 uVar10;
  undefined4 uVar11;
  undefined1 auStack_e8 [32];
  undefined1 local_c8;
  undefined4 local_c0;
  undefined4 local_b8;
  undefined4 local_a8;
  undefined4 local_a4;
  undefined8 local_a0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_98;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_90;
  undefined7 uStack_8f;
  undefined8 local_80;
  ulonglong local_78;
  undefined1 local_70;
  undefined7 uStack_6f;
  undefined8 local_60;
  ulonglong local_58;
  ulonglong local_50;

  local_a0 = 0xfffffffffffffffe;
  local_50 = DAT_1403fff60 ^ (ulonglong)auStack_e8;
  bVar2 = true;
  local_58 = 0xf;
  lVar8 = 0;
  local_60 = 0;
  local_70 = 0;
  local_98 = param_1;
  FUN_140004e60(&local_70,"WorldSelectMenu");
  uVar4 = FUN_140008a50();
  lVar5 = FUN_14001dc6c(uVar4,&local_70);
  if (0xf < local_58) {
    FUN_140004184(CONCAT71(uStack_6f,local_70),local_58 + 1);
  }
  if (((lVar5 == 0) || (DAT_14040b6b8 == 0)) || (*(longlong *)(DAT_14040b6b8 + 0x118) == 0)) {
    if (0xf < *(ulonglong *)(param_1 + 0x18)) {
      FUN_140004184(*(undefined8 *)param_1,*(ulonglong *)(param_1 + 0x18) + 1,1);
    }
    *(undefined8 *)(param_1 + 0x18) = 0xf;
    *(undefined8 *)(param_1 + 0x10) = 0;
    if (0xf < *(ulonglong *)(param_1 + 0x18)) {
      param_1 = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)param_1;
    }
    *param_1 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  }
  else {
    pbVar7 = param_1;
    if (0xf < *(ulonglong *)(param_1 + 0x18)) {
      pbVar7 = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)param_1;
    }
    local_58 = 0xf;
    local_60 = 0;
    local_70 = 0;
    if (*pbVar7 != (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0) {
      lVar8 = -1;
      do {
        lVar8 = lVar8 + 1;
      } while (pbVar7[lVar8] != (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0
              );
    }
    FUN_140004e60(&local_70,pbVar7,lVar8);
    _Buf1 = (undefined8 *)FUN_14008c280(&local_90,&local_70);
    puVar1 = _Buf1 + 2;
    if (0xf < (ulonglong)_Buf1[3]) {
      _Buf1 = (undefined8 *)*_Buf1;
    }
    _Size = 5;
    if (*puVar1 < 5) {
      _Size = *puVar1;
    }
    if ((_Size == 0) || (uVar3 = memcmp(_Buf1,"start",_Size), uVar3 == 0)) {
      if (*puVar1 < 5) {
        uVar3 = 0xffffffff;
      }
      else {
        uVar3 = (uint)(5 < *puVar1);
      }
    }
    if (0xf < local_78) {
      FUN_140004184(CONCAT71(uStack_8f,local_90),local_78 + 1,1);
    }
    local_78 = 0xf;
    local_80 = 0;
    local_90 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    if (0xf < local_58) {
      FUN_140004184(CONCAT71(uStack_6f,local_70),local_58 + 1,1);
    }
    if (uVar3 == 0) {
      local_58 = 0xf;
      local_60 = 0;
      local_70 = 0;
      FUN_140004e60(&local_70,"Enter a world name to join friends or create your own!",0x36);
      FUN_14002ed78(DAT_14040b6b8,&local_70);
      if (0xf < local_58) {
        FUN_140004184(CONCAT71(uStack_6f,local_70),local_58 + 1,1);
      }
      DAT_14040b6a4 = DAT_14040b6a4 + 0x17;
      bVar2 = true;
    }
    else if (*(longlong *)(param_1 + 0x10) == 0) {
      local_58 = 0xf;
      local_60 = 0;
      local_70 = 0;
      FUN_140004e60(&local_70,"Enter a unique name to create a new world!",0x2a);
      FUN_14002ed78(DAT_14040b6b8,&local_70);
      if (0xf < local_58) {
        FUN_140004184(CONCAT71(uStack_6f,local_70),local_58 + 1,1);
      }
    }
    else if (param_2 == -1) {
      local_58 = 0xf;
      local_60 = 0;
      local_70 = 0;
      FUN_140004e60(&local_70,"Invalid world name - please try again!",0x26);
      FUN_14002ed78(DAT_14040b6b8,&local_70);
      if (0xf < local_58) {
        FUN_140004184(CONCAT71(uStack_6f,local_70),local_58 + 1,1);
      }
      DAT_14040b6a8 = DAT_14040b6a8 + 2.0;
    }
    else {
      local_78 = 0xf;
      local_80 = 0;
      local_90 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      if (param_2 == 1) {
        FUN_140004e60(&local_90,"Hit Enter or tap \'Create World\' to make this world!",0x33);
        FUN_14002ed78(DAT_14040b6b8,&local_90);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_90);
        bVar2 = false;
      }
      else {
        FUN_140004e60(&local_90,"Hit Enter or tap \'Enter World\' to join this world!",0x32);
        FUN_14002ed78(DAT_14040b6b8,&local_90);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_90);
      }
    }
    local_a8 = 1;
    local_a4 = 0x3f800000;
    uVar9 = FUN_1400910b0(0x41a00000);
    DAT_14040b6a8 = DAT_14040b6a8 + 4.0;
    FUN_1400068b8();
    FUN_140026198(DAT_14040b6c8,0);
    FUN_1400302f0(&local_a8,&local_a4,0x41100000);
    local_80 = 0;
    if (bVar2) {
      local_78 = 0;
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_90,false,0)
      ;
      FUN_140004e60(&local_90,"Enter World");
      FUN_14002ed78(DAT_14040b6c0,&local_90);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_90);
      if (DAT_14040b6a8 < 120.903) {
        DAT_14040b6a4 = DAT_14040b6a4 - DAT_14040b6a0;
      }
      FUN_14002a7c4(DAT_14040b6c0,local_a8,local_a4);
      local_80 = 0;
      local_78 = 0;
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_90,false,0)
      ;
      FUN_140004e60(&local_90,"pos2d",5);
      puVar6 = (undefined4 *)FUN_14006a64c(DAT_14040b6c0 + 0x88,&local_90);
      uVar10 = FUN_1400910b0(0x441d8000);
      uVar11 = FUN_1400910dc(0x44160000);
      *puVar6 = 3;
      puVar6[4] = uVar11;
      puVar6[5] = uVar10;
      if (*(longlong *)(puVar6 + 0x10) != 0) {
        FUN_14000b018(*(longlong *)(puVar6 + 0x10),puVar6);
      }
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_90);
      if (DAT_14040b6a8 < 194.243) {
        DAT_14040b6a4 = DAT_14040b6a4 - DAT_14040b6a0;
      }
    }
    else {
      local_78 = 0xf;
      local_90 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_90,"Create World");
      FUN_14002ed78(DAT_14040b6c0,&local_90);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_90);
      FUN_14002a7c4(DAT_14040b6c0,local_a8,local_a4);
      local_80 = 0;
      local_78 = 0;
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_90,false,0)
      ;
      FUN_140004e60(&local_90,"pos2d",5);
      puVar6 = (undefined4 *)FUN_14006a64c(DAT_14040b6c0 + 0x88,&local_90);
      uVar10 = FUN_1400910b0(0x441d8000);
      uVar11 = FUN_1400910dc(0x4404c000);
      *puVar6 = 3;
      puVar6[4] = uVar11;
      puVar6[5] = uVar10;
      if (*(longlong *)(puVar6 + 0x10) != 0) {
        FUN_14000b018(*(longlong *)(puVar6 + 0x10),puVar6);
      }
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_90);
    }
    local_b8 = local_a8;
    local_c0 = local_a4;
    local_c8 = 1;
    DAT_14040b6c8 = FUN_14021eea0(DAT_14040b6c0,0xccb887ff,0xccb887ff,uVar9);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(param_1);
  }
  return;
}
