
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401adfd8(longlong param_1,int *param_2)

{
  char cVar1;
  char cVar2;
  undefined1 uVar3;
  int iVar4;
  undefined4 uVar5;
  ulong uVar6;
  longlong lVar7;
  undefined8 uVar8;
  undefined1 *puVar9;
  char *pcVar10;
  uint uVar11;
  ulonglong uVar13;
  ulonglong uVar14;
  uint uVar15;
  undefined1 auStack_118 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_f8;
  undefined1 local_f0;
  undefined7 uStack_ef;
  longlong local_e8;
  undefined8 local_e0;
  undefined8 local_d8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_d0;
  undefined8 local_c8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_c0;
  undefined7 uStack_bf;
  undefined8 local_b0;
  ulonglong local_a8;
  undefined1 local_a0;
  undefined7 uStack_9f;
  longlong local_98;
  undefined8 local_90;
  ulonglong local_88;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_80;
  undefined7 uStack_7f;
  undefined8 local_70;
  ulonglong local_68;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_60 [16];
  undefined8 local_50;
  undefined8 local_48;
  ulonglong local_40;
  ulonglong uVar12;

  local_c8 = 0xfffffffffffffffe;
  local_40 = DAT_1403fff60 ^ (ulonglong)auStack_118;
  uVar14 = 0;
  local_d0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
             ((ulonglong)local_d0 & 0xffffffff00000000);
  if (*param_2 == 0) {
    *param_2 = 5;
    param_2[4] = 0;
    if (*(longlong *)(param_2 + 0x10) != 0) {
      FUN_14000b018();
    }
  }
  iVar4 = param_2[4];
  local_d0 = &local_c0;
  local_a8 = 0xf;
  local_b0 = 0;
  local_c0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004d38(&local_c0,param_2 + 0x2c,0,0xffffffffffffffff);
  local_88 = 0xf;
  local_90 = 0;
  local_a0 = 0;
  FUN_140004d38(&local_a0,param_2 + 0x1a,0,0xffffffffffffffff);
  FUN_1402c49ac(iVar4,&local_a0,&local_c0);
  lVar7 = FUN_1400a6e18();
  *(undefined1 *)(*(longlong *)(lVar7 + 0x1010) + 0x125) = 1;
  if (param_2[0x36] == 2) {
    local_a8 = 0xf;
    local_b0 = 0;
    local_c0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004d38(&local_c0,param_2 + 0x3e,0,0xffffffffffffffff);
    local_88 = 0xf;
    local_90 = 0;
    local_a0 = 0;
    uVar12 = uVar14;
    uVar13 = uVar14;
    uVar11 = 0xffffffff;
    while( true ) {
      uVar15 = uVar11;
      local_d8 = 0xf;
      local_e0 = 0;
      local_f0 = 0;
      FUN_140004e60(&local_f0,&DAT_14034a49c,1);
      uVar8 = FUN_14008d348(&local_80,&local_c0,&local_f0);
      lVar7 = FID_conflict_operator_(&local_a0,uVar8);
      lVar7 = *(longlong *)(lVar7 + 0x10);
      if (0xf < local_68) {
        FUN_140004184(CONCAT71(uStack_7f,local_80),local_68 + 1,1);
      }
      if (lVar7 == 0) break;
      uVar11 = (int)uVar12 + 1;
      uVar12 = (ulonglong)uVar11;
      local_d8 = 0xf;
      local_e0 = 0;
      local_f0 = 0;
      FUN_140004d38(&local_f0,&local_a0,0,0xffffffffffffffff);
      cVar1 = FUN_1400a1240(&local_f0);
      if (cVar1 == '\0') {
        puVar9 = &local_a0;
        if (0xf < local_88) {
          puVar9 = (undefined1 *)CONCAT71(uStack_9f,local_a0);
        }
        iVar4 = FUN_14008c084(puVar9,0);
        uVar13 = (ulonglong)(uint)((int)uVar13 + iVar4);
        DAT_14040b380 = DAT_14040b380 + 53703.5;
        uVar11 = uVar15;
      }
    }
    FUN_1401b011c(param_1,uVar13,uVar15);
    if (0xf < local_88) {
      FUN_140004184(CONCAT71(uStack_9f,local_a0),local_88 + 1,1);
    }
    local_88 = 0xf;
    local_90 = 0;
    local_a0 = 0;
    if (0xf < local_a8) {
      FUN_140004184(CONCAT71(uStack_bf,local_c0),local_a8 + 1,1);
    }
  }
  lVar7 = FUN_1400a6e18();
  *(undefined1 *)(lVar7 + 0x1331) = 0;
  lVar7 = FUN_1400a6e18();
  *(undefined1 *)(lVar7 + 0x1332) = 0;
  DAT_14040b37c = DAT_14040b37c + 1;
  local_f8 = &local_c0;
  local_a8 = 0xf;
  local_b0 = 0;
  local_c0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_c0,"audio/mp3/about_theme.mp3");
  uVar8 = FUN_1400a6e18();
  FUN_1401b5920(uVar8,&local_c0);
  uVar8 = FUN_1400a6e18();
  FUN_1400a69ac(uVar8);
  cVar1 = '\x01';
  if (param_2[0x48] == 2) {
    local_a8 = 0xf;
    local_b0 = 0;
    local_c0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_c0,&DAT_14034a4b4,1);
    FUN_14008d238(&local_a0,param_2 + 0x50);
    if (0xf < local_a8) {
      FUN_140004184(CONCAT71(uStack_bf,local_c0));
    }
    local_a8 = 0xf;
    local_b0 = 0;
    local_c0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    lVar7 = CONCAT71(uStack_9f,local_a0);
    uVar12 = 0;
    if (local_98 - lVar7 >> 5 != 0) {
      do {
        DAT_14040b380 = DAT_14040b380 + 6.0;
        cVar2 = FUN_1401b4fbc(uVar12 * 0x20 + lVar7,"use_beta_files");
        if (cVar2 != '\0') {
          FUN_14020a070("Using beta files");
          lVar7 = FUN_1400a6e18();
          *(undefined1 *)(lVar7 + 0x1331) = 1;
          DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
          lVar7 = CONCAT71(uStack_9f,local_a0);
        }
        cVar2 = FUN_1401b4fbc(uVar12 * 0x20 + lVar7,"use_mod_beta_files");
        if (cVar2 != '\0') {
          FUN_14020a070("Using test server media...");
          lVar7 = FUN_1400a6e18();
          *(undefined1 *)(lVar7 + 0x1332) = 1;
        }
        local_48 = 0xf;
        local_50 = 0;
        local_60[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004e60(local_60,&DAT_14034a4fc,1);
        FUN_14008d238(&local_f0);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_60);
        lVar7 = CONCAT71(uStack_ef,local_f0);
        if (1 < (ulonglong)(local_e8 - lVar7 >> 5)) {
          cVar2 = FUN_1401b4fbc(lVar7,"choosemusic");
          if (cVar2 != '\0') {
            local_f8 = &local_80;
            local_68 = 0xf;
            local_70 = 0;
            local_80 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
            FUN_140004d38(&local_80,lVar7 + 0x20,0,0xffffffffffffffff);
            uVar8 = FUN_1400a6e18();
            FUN_1401b5920(uVar8,&local_80);
            lVar7 = CONCAT71(uStack_ef,local_f0);
          }
          cVar2 = FUN_1401b4fbc(lVar7,"proto");
          if (cVar2 != '\0') {
            uVar5 = FUN_14008d5fc(lVar7 + 0x20);
            uVar8 = FUN_1400a6e18();
            FUN_1400a69ac(uVar8,uVar5);
            lVar7 = CONCAT71(uStack_ef,local_f0);
          }
          cVar2 = FUN_1401b4fbc(lVar7,"active_holiday");
          if (cVar2 != '\0') {
            pcVar10 = (char *)(lVar7 + 0x20);
            if (0xf < *(ulonglong *)(lVar7 + 0x38)) {
              pcVar10 = *(char **)pcVar10;
            }
            iVar4 = FID_conflict_atoi(pcVar10);
            *(int *)(param_1 + 0x2c4) = iVar4;
            lVar7 = CONCAT71(uStack_ef,local_f0);
          }
          cVar2 = FUN_1401b4fbc(lVar7,"server_tick");
          if (cVar2 != '\0') {
            pcVar10 = (char *)(lVar7 + 0x20);
            if (0xf < *(ulonglong *)(lVar7 + 0x38)) {
              pcVar10 = *(char **)pcVar10;
            }
            uVar6 = strtoul(pcVar10,(char **)&local_d0,0);
            *(ulong *)(param_1 + 0x2c8) = uVar6;
            uVar8 = FUN_1400a2050();
            uVar5 = FUN_1400077e8(uVar8);
            uVar5 = FUN_140008a88(uVar5);
            *(undefined4 *)(param_1 + 0x2cc) = uVar5;
            lVar7 = CONCAT71(uStack_ef,local_f0);
          }
          cVar2 = FUN_1401b4fbc(lVar7);
          if (cVar2 != '\0') {
            uVar3 = FUN_1401b4fbc(lVar7 + 0x20);
            *(undefined1 *)(param_1 + 0x2d0) = uVar3;
          }
        }
        FUN_14000bc94(&local_f0);
        lVar7 = CONCAT71(uStack_9f,local_a0);
        uVar12 = (ulonglong)((int)uVar12 + 1);
      } while (uVar12 < (ulonglong)(local_98 - lVar7 >> 5));
    }
    FUN_14000bc94(&local_a0);
  }
  iVar4 = FUN_140078ae0();
  if (iVar4 == 4) {
    local_70 = 0;
    local_68 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_80,false,0);
    FUN_140004e60(&local_80,"forceIAPsync",0xc);
    local_d0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
               CONCAT44(local_d0._4_4_,1);
    lVar7 = FUN_1400a6e18();
    lVar7 = FUN_14006a6c8(lVar7 + 0x1088,&local_80);
    uVar14 = 1;
    if (lVar7 != 0) goto LAB_1401ae5dd;
  }
  cVar1 = (char)uVar14;
  uVar14 = 0;
LAB_1401ae5dd:
  if (cVar1 != '\0') {
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_80);
  }
  if ((char)uVar14 != '\0') {
    DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
    lVar7 = FUN_1400a6e18();
    *(undefined1 *)(lVar7 + 0xf40) = 1;
    lVar7 = FUN_1400a6e18();
    FUN_140063b3c(lVar7 + 0xc98);
  }
  return;
}
