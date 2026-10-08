
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1402c50f0(void)

{
  ulonglong *puVar1;
  char cVar2;
  uint uVar3;
  longlong lVar4;
  undefined8 uVar5;
  longlong lVar6;
  void *pvVar7;
  undefined8 *_Buf1;
  undefined8 uVar8;
  undefined8 uVar9;
  char *pcVar10;
  size_t _Size;
  undefined1 auStack_c8 [32];
  undefined1 local_a8 [16];
  undefined8 local_98;
  undefined8 local_90;
  undefined1 *local_88;
  undefined1 *local_80;
  undefined8 local_78;
  undefined1 local_68 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_48;
  undefined7 uStack_47;
  undefined8 local_38;
  ulonglong local_30;
  ulonglong local_28;

  local_78 = 0xfffffffffffffffe;
  local_28 = DAT_1403fff60 ^ (ulonglong)auStack_c8;
  lVar4 = 0;
  if (DAT_14050beb0 == DAT_14050beb8) {
    _DAT_14050bea4 = _DAT_14050bea4 + 1;
    local_30 = 0xf;
    local_38 = 0;
    local_48 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_48,"action|enter_game\n",0x12);
    lVar4 = FUN_1400a6e18();
    FUN_14028503c(2,&local_48,*(undefined8 *)(*(longlong *)(lVar4 + 0x1010) + 0xe8));
    if (0xf < local_30) {
      FUN_140004184(CONCAT71(uStack_47,local_48),local_30 + 1,1);
    }
    FUN_1400999a8("Entering game...");
    lVar4 = FUN_1400f0780();
    if (lVar4 != 0) {
      uVar5 = FUN_1400f0780();
      FUN_1400e1a7c(uVar5);
      if (DAT_14050bea8 < 140.228) {
        _DAT_14050bea4 = _DAT_14050bea4 - DAT_14050be99;
      }
    }
  }
  else {
    lVar6 = FUN_1400a6e18();
    if (*(char *)(lVar6 + 0x1331) == '\0') {
      lVar6 = (DAT_14050beb8 - DAT_14050beb0) / 0x12 + (DAT_14050beb8 - DAT_14050beb0 >> 0x3f);
      FUN_14020a070("Updating items... (`w%d``/`w%d``)",
                    ((longlong)DAT_14050be9c - ((lVar6 >> 2) - (lVar6 >> 0x3f))) + 1);
      local_30 = 0xf;
      local_38 = 0;
      local_48 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_48,"InitConnection",0xe);
      uVar5 = FUN_140008a50();
      uVar5 = FUN_14001dc6c(uVar5,&local_48);
      if (0xf < local_30) {
        FUN_140004184(CONCAT71(uStack_47,local_48),local_30 + 1,1);
      }
      local_30 = 0xf;
      local_38 = 0;
      local_48 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      _DAT_14050bea4 = _DAT_14050bea4 - ((int)DAT_14050be99 + (int)DAT_14050bea8);
      pvVar7 = operator_new(0x160);
      lVar6 = lVar4;
      local_80 = pvVar7;
      if (pvVar7 != (void *)0x0) {
        local_90 = 0xf;
        local_98 = 0;
        local_a8[0] = 0;
        FUN_140004e60(local_a8,"Downloader",10);
        lVar6 = FUN_14001d394(pvVar7,local_a8);
      }
      uVar5 = FUN_14001daa8(uVar5,lVar6);
      _DAT_14050bea4 = _DAT_14050bea4 + 0x2c;
      local_88 = operator_new(0xe0);
      lVar6 = lVar4;
      if (local_88 != (undefined1 *)0x0) {
        lVar6 = FUN_1401a2144(local_88);
      }
      uVar5 = FUN_14001e3b0(uVar5,lVar6);
      local_90 = 0xf;
      local_98 = 0;
      local_a8[0] = 0;
      FUN_140004d38(local_a8,DAT_14050beb8 + -0x28,0,0xffffffffffffffff);
      _Buf1 = (undefined8 *)FUN_14008e198(&local_48,local_a8);
      puVar1 = _Buf1 + 2;
      if (0xf < (ulonglong)_Buf1[3]) {
        _Buf1 = (undefined8 *)*_Buf1;
      }
      _Size = 5;
      if (*puVar1 < 5) {
        _Size = *puVar1;
      }
      if ((_Size == 0) || (uVar3 = memcmp(_Buf1,"rttex",_Size), uVar3 == 0)) {
        if (*puVar1 < 5) {
          uVar3 = 0xffffffff;
        }
        else {
          uVar3 = (uint)(5 < *puVar1);
        }
      }
      if (0xf < local_30) {
        FUN_140004184(CONCAT71(uStack_47,local_48),local_30 + 1,1);
      }
      if (uVar3 == 0) {
        local_88 = local_a8;
        local_90 = 0xf;
        local_98 = 0;
        local_a8[0] = 0;
        FUN_140004d38(local_a8,DAT_14050beb8 + -0x28,0,0xffffffffffffffff);
        uVar8 = FUN_140008a6c();
        cVar2 = FUN_140069720(uVar8,local_a8);
        if (cVar2 != '\0') {
          pcVar10 = (char *)(DAT_14050beb8 + -0x28);
          if (0xf < *(ulonglong *)(DAT_14050beb8 + -0x10)) {
            pcVar10 = *(char **)pcVar10;
          }
          local_30 = 0xf;
          local_38 = 0;
          local_48 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
          if (*pcVar10 != '\0') {
            lVar4 = -1;
            do {
              lVar4 = lVar4 + 1;
            } while (pcVar10[lVar4] != '\0');
          }
          FUN_140004e60(&local_48,pcVar10,lVar4);
          uVar8 = FUN_140008a6c();
          FUN_140069a10(uVar8,&local_48,1);
          if (0xf < local_30) {
            FUN_140004184(CONCAT71(uStack_47,local_48),local_30 + 1,1);
          }
        }
      }
      lVar4 = DAT_14050beb8;
      uVar8 = FUN_140008a6c();
      FUN_140069a10(uVar8,lVar4 + -0x48,1);
      local_88 = local_a8;
      local_90 = 0xf;
      local_98 = 0;
      local_a8[0] = 0;
      FUN_140004d38(local_a8,DAT_14050beb8 + -0x48,0,0xffffffffffffffff);
      uVar8 = FUN_1400a6e18();
      uVar8 = FUN_1400a5b5c(uVar8,&local_48,local_a8);
      uVar9 = FUN_140008a6c();
      FUN_140069a10(uVar9,uVar8,1);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_48);
      local_88 = local_68;
      local_80 = local_a8;
      uVar8 = FUN_140057bcc(local_68,&DAT_1403fef58);
      local_90 = 0xf;
      local_98 = 0;
      local_a8[0] = 0;
      FUN_140004d38(local_a8,&DAT_1403fef38,0,0xffffffffffffffff);
      lVar4 = DAT_14050beb8;
      local_38 = 0;
      local_30 = 0;
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_48,false,0)
      ;
      FUN_140004d38(&local_48,lVar4 + -0x48,0,0xffffffffffffffff);
      FUN_1401a245c(uVar5,&local_48,local_a8,uVar8);
      FUN_140088734(DAT_14050beb8 + -0x48);
      DAT_14050beb8 = DAT_14050beb8 + -0x48;
    }
    else {
      lVar4 = FUN_1400f0780();
      if (lVar4 != 0) {
        uVar5 = FUN_1400f0780();
        FUN_1400e1a7c(uVar5);
      }
      local_30 = 0xf;
      local_38 = 0;
      local_48 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_48,"action|enter_game\n",0x12);
      lVar4 = FUN_1400a6e18();
      FUN_14028503c(2,&local_48,*(undefined8 *)(*(longlong *)(lVar4 + 0x1010) + 0xe8));
      if (0xf < local_30) {
        FUN_140004184(CONCAT71(uStack_47,local_48),local_30 + 1,1);
      }
      FUN_14020a070("BETA MODE: Skipping file updates...");
    }
  }
  return;
}
