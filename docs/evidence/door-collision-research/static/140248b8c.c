/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140248b8c(longlong param_1)

{
  byte bVar1;
  byte bVar2;
  bool bVar3;
  bool bVar4;
  bool bVar5;
  bool bVar6;
  char cVar7;
  undefined2 uVar8;
  ushort uVar9;
  short sVar10;
  int iVar11;
  int iVar12;
  int iVar13;
  undefined4 uVar14;
  int iVar15;
  undefined8 uVar16;
  longlong lVar17;
  longlong lVar18;
  undefined8 uVar19;
  longlong lVar20;
  longlong lVar21;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar22;
  uint uVar23;
  char *pcVar24;
  float fVar25;
  undefined1 auStack_2d8 [32];
  undefined1 local_2b8;
  undefined4 local_2b0;
  undefined1 local_2a8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_298;
  longlong local_290;
  undefined4 local_280;
  float local_278;
  float local_274;
  float local_270;
  float local_26c;
  float local_268;
  float local_264;
  undefined8 local_258;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_250 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_230;
  undefined7 uStack_22f;
  undefined8 local_220;
  ulonglong local_218;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_210 [16];
  longlong local_200;
  undefined8 local_1f0 [2];
  longlong local_1e0;
  ulonglong local_1d8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_1d0;
  undefined7 uStack_1cf;
  longlong local_1c8;
  undefined8 local_1c0;
  ulonglong local_1b8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_1b0 [16];
  longlong local_1a0;
  undefined8 local_198;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_190;
  undefined7 uStack_18f;
  undefined8 local_180;
  ulonglong local_178;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_170 [16];
  undefined8 local_160;
  undefined8 local_158;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_150 [16];
  undefined8 local_140;
  undefined8 local_138;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_130 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_110 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_f0 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_d0 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_b0 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_90 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_70 [32];
  ulonglong local_50;
  
  local_258 = 0xfffffffffffffffe;
  local_50 = DAT_1403fff60 ^ (ulonglong)auStack_2d8;
  lVar20 = 0;
  local_280 = 0;
  FUN_140255c84(param_1,&local_278);
  local_264 = local_274 + (local_26c - local_274) * 0.5;
  local_268 = (local_270 - local_278) * 0.5 + local_278;
  uVar16 = FUN_1401b4bb8();
  lVar17 = FUN_14029f384(uVar16,&local_268);
  if (lVar17 == 0) {
    return;
  }
  bVar5 = true;
  if ((*(byte *)(param_1 + 0x230) & 1) == 0) {
    lVar18 = FUN_1400a6e70();
    cVar7 = FUN_14028e780(lVar17,*(undefined4 *)(param_1 + 0x1e4),*(undefined8 *)(lVar18 + 0x128),1)
    ;
    if (cVar7 != '\0') {
      FUN_140246e7c(param_1,lVar17);
    }
  }
  bVar4 = false;
  if (((((*(short *)(param_1 + 0x342) == 0x139e) || (*(short *)(param_1 + 0x342) == 0x145c)) &&
       (cVar7 = FUN_1400b7a10(param_1 + 0x3c8), cVar7 != '\0')) &&
      ((*(short *)(lVar17 + 4) == 0 || (cVar7 = Tile_IsPlantedTree(lVar17), cVar7 != '\0')))) &&
     ((*(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5 != 0.0 &&
      ((*(char *)(param_1 + 0x184) != '\0' && (*(short *)(lVar17 + 4) == 0)))))) {
    uVar16 = FUN_1401b4bb8();
    cVar7 = FUN_1402a08d4(uVar16,lVar17);
    if ((cVar7 != '\0') && (cVar7 = FUN_14028ec90(lVar17), cVar7 == '\0')) {
      lVar18 = FUN_1400a6e70();
      uVar14 = *(undefined4 *)(lVar18 + 0x1f0);
      uVar16 = FUN_1400a20d8();
      uVar16 = FUN_1402788a8(uVar16,uVar14);
      DAT_14040b7b0 = DAT_14040b7b0 + 4.0;
      uVar19 = FUN_1400a6e70();
      cVar7 = FUN_1401ab618(uVar19,uVar16);
      if (cVar7 != '\0') {
        uVar16 = FUN_1400a6e70();
        FUN_1401a9668(uVar16,lVar17,uVar14);
      }
    }
  }
  cVar7 = FUN_14028f154(lVar17);
  if ((cVar7 != '\0') && (lVar18 = *(longlong *)(lVar17 + 0x28), lVar18 != 0)) {
    iVar15 = *(int *)(lVar18 + 0x70);
    iVar11 = *(int *)(lVar18 + 0xc);
    local_1b8 = 0xf;
    local_1c0 = 0;
    local_1d0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    if ((iVar15 == 0) || (iVar11 == 0)) {
      FUN_140004e60(&local_1d0,"`2Vending Machine``\n`wOUT OF ORDER``",0x24);
    }
    else {
      uVar16 = FUN_1400a20d8();
      uVar16 = FUN_140278860(uVar16,iVar15);
      uVar16 = FUN_140272220(uVar16,local_1f0,1);
      uVar16 = FUN_1400118c4(&local_190,&DAT_140360580,uVar16);
      uVar16 = FUN_1400313b0(&local_230,uVar16," Vending Machine``\n");
      FID_conflict_operator_(&local_1d0,uVar16);
      if (0xf < local_218) {
        FUN_140004184(CONCAT71(uStack_22f,local_230),local_218 + 1,1);
      }
      local_218 = 0xf;
      local_220 = 0;
      local_230 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      if (0xf < local_178) {
        FUN_140004184(CONCAT71(uStack_18f,local_190),local_178 + 1,1);
      }
      local_178 = 0xf;
      local_180 = 0;
      local_190 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      if (0xf < local_1d8) {
        FUN_140004184(local_1f0[0],local_1d8 + 1,1);
      }
      if (iVar11 < 0) {
        uVar16 = FUN_140031558(local_1f0,-iVar11);
        uVar16 = FUN_1400313b0(&local_230,uVar16," per World Lock");
        FUN_1400149a8(&local_1d0,uVar16,0,0xffffffffffffffff);
        if (0xf < local_218) {
          FUN_140004184(CONCAT71(uStack_22f,local_230),local_218 + 1,1);
        }
      }
      else {
        uVar16 = FUN_140031558(local_1f0,iVar11);
        uVar16 = FUN_1400313b0(&local_230,uVar16," World Locks each");
        FUN_1400149a8(&local_1d0,uVar16,0,0xffffffffffffffff);
        if (0xf < local_218) {
          FUN_140004184(CONCAT71(uStack_22f,local_230),local_218 + 1,1);
        }
      }
      local_218 = 0xf;
      local_220 = 0;
      local_230 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      if (0xf < local_1d8) {
        FUN_140004184(local_1f0[0],local_1d8 + 1,1);
      }
    }
    lVar20 = FUN_1400a6e70();
    local_2a8 = 0;
    local_2b0 = 1;
    local_2b8 = 0;
    lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,&local_1d0,1);
    if (lVar20 != 0) {
      FUN_1402a5a0c(lVar20,0x1e1e1eff,0xc8c8c8ff);
    }
    if (0xf < local_1b8) {
      FUN_140004184(CONCAT71(uStack_1cf,local_1d0),local_1b8 + 1,1);
    }
    goto LAB_14024b059;
  }
  cVar7 = Tile_IsPlantedTree(lVar17);
  if (cVar7 == '\0') {
    sVar10 = FUN_140292ca0(lVar17);
    if (sVar10 == 0xc80) {
      lVar18 = FUN_1400a6e70();
      iVar15 = FUN_14029b208(*(undefined8 *)(lVar18 + 0x128));
      if (iVar15 == 0xc) goto LAB_14024946d;
      lVar18 = FUN_1400a6e70();
      iVar15 = FUN_14029b208(*(undefined8 *)(lVar18 + 0x128));
      if (iVar15 == 0xd) goto LAB_14024946d;
      lVar20 = FUN_1400a6e70();
      FUN_1402911d8(lVar17,local_210,*(undefined4 *)(param_1 + 0x1e4),
                    *(undefined8 *)(lVar20 + 0x128));
      if (local_200 != 0) {
        iVar15 = FUN_1402d3d58();
        if (iVar15 % 100 == 0x3e) {
          DAT_14040b7b0 = DAT_14040b7b0 + (float)(int)DAT_14040b7a8;
        }
        lVar20 = FUN_1400a6e70();
        local_2a8 = 0;
        local_2b0 = 1;
        local_2b8 = 0;
        lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,local_210,1);
        DAT_14040b7b0 = DAT_14040b7b0 + 8.0;
        if (lVar20 != 0) {
          FUN_1402a5a0c(lVar20,0x345f41ff,0x4ea168ff);
        }
      }
    }
    else {
LAB_14024946d:
      sVar10 = FUN_140292ca0(lVar17);
      if (sVar10 == 0xcf4) {
        lVar20 = FUN_1400a6e70();
        FUN_1402914f8(lVar17,local_210,*(undefined4 *)(param_1 + 0x1e4),
                      *(undefined8 *)(lVar20 + 0x128));
        DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
        if (local_200 != 0) {
          lVar20 = FUN_1400a6e70();
          local_2a8 = 0;
          local_2b0 = 1;
          local_2b8 = 0;
          lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,local_210,1);
          DAT_14040b7b0 = DAT_14040b7b0 + 46584.6;
          if (lVar20 != 0) {
            FUN_1402a5a0c(lVar20,0x404040ff,0x969696ff);
          }
        }
      }
      else {
        uVar9 = *(ushort *)(lVar17 + 4);
        lVar18 = FUN_1400a20d8();
        if ((*(int *)((ulonglong)uVar9 * 0x378 + 4 + *(longlong *)(lVar18 + 8)) == 0x62) &&
           (*(longlong *)(lVar17 + 0x28) != 0)) {
          FUN_140291e30(lVar17,local_210);
          if (local_200 != 0) {
            lVar20 = FUN_1400a6e70();
            local_2a8 = 0;
            local_2b0 = 1;
            local_2b8 = 0;
            lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,local_210,1);
            if (lVar20 != 0) {
              FUN_1402a5a0c(lVar20,0x252581ff,0x2828ffff);
            }
          }
        }
        else {
          sVar10 = FUN_140292ca0(lVar17);
          if (((sVar10 == 0xee2) || (sVar10 = FUN_140292ca0(lVar17), sVar10 == 0x15f8)) ||
             (sVar10 = FUN_140292ca0(lVar17), sVar10 == 0x18b8)) {
            uVar16 = FUN_1400a6e18();
            cVar7 = FUN_1400a5fc8(uVar16,4);
            if (cVar7 != '\0') goto LAB_14024b059;
            FUN_1402922a8(lVar17,local_1f0);
            if (local_1e0 != 0) {
              lVar20 = FUN_1400a6e70();
              local_2a8 = 0;
              local_2b0 = 1;
              local_2b8 = 0;
              lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,local_1f0,1);
              if (lVar20 != 0) {
                FUN_1402a5a0c(lVar20,0xa4711cff,0xc6ff33ff);
              }
            }
            pbVar22 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_1f0;
            goto LAB_14024b04e;
          }
          sVar10 = FUN_140292ca0(lVar17);
          if (sVar10 == 0xd1a) {
            DAT_14040b7b0 = DAT_14040b7b0 + 8.0;
            lVar20 = FUN_1400a6e70();
            FUN_1402918e4(lVar17,local_210,*(undefined4 *)(param_1 + 0x1e4),
                          *(undefined8 *)(lVar20 + 0x128));
            if (local_200 != 0) {
              lVar20 = FUN_1400a6e70();
              local_2a8 = 0;
              local_2b0 = 1;
              local_2b8 = 0;
              lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,local_210,1);
              if (lVar20 != 0) {
                FUN_1402a5a0c(lVar20,0x404040ff,0x969696ff);
              }
            }
          }
          else {
            sVar10 = FUN_140292ca0(lVar17);
            if (sVar10 != 0xe8c) {
              sVar10 = FUN_140292ca0(lVar17);
              if (sVar10 == 0xc7a) {
                lVar20 = FUN_1400a6e70();
                uVar16 = FUN_140290744(lVar17,local_250,*(undefined4 *)(param_1 + 0x1e4),
                                       *(undefined8 *)(lVar20 + 0x128));
                lVar20 = FUN_1400a6e70();
                local_2a8 = 0;
                local_2b0 = 1;
                local_2b8 = 0;
                lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,uVar16,1);
LAB_14024976a:
                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_250);
                if (lVar20 == 0) goto LAB_14024b059;
                uVar16 = 0x64ff;
                uVar19 = 0x6464ffff;
              }
              else {
                sVar10 = FUN_140292ca0(lVar17);
                if (sVar10 == 0xde6) {
                  lVar20 = FUN_1400a6e70();
                  uVar16 = FUN_1402908d4(lVar17,local_250,*(undefined4 *)(param_1 + 0x1e4),
                                         *(undefined8 *)(lVar20 + 0x128));
                  lVar20 = FUN_1400a6e70();
                  local_2a8 = 0;
                  local_2b0 = 1;
                  local_2b8 = 0;
                  lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,uVar16,1);
                  goto LAB_14024976a;
                }
                cVar7 = FUN_14028f22c(lVar17);
                if (cVar7 == '\0') {
                  sVar10 = FUN_140292ca0(lVar17);
                  if (sVar10 == 0x262) {
                    lVar20 = FUN_1400a6e70();
                    uVar16 = FUN_140290d0c(lVar17,local_250,*(undefined4 *)(param_1 + 0x1e4),
                                           *(undefined8 *)(lVar20 + 0x128));
                    lVar20 = FUN_1400a6e70();
                    local_2a8 = 0;
                    local_2b0 = 1;
                    local_2b8 = 0;
                    lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,uVar16,1);
                    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_250);
                    if (lVar20 == 0) goto LAB_14024b059;
                    uVar19 = 0xffffffff;
                    uVar16 = 0xf777ffff;
                  }
                  else {
                    cVar7 = FUN_14028f054(lVar17);
                    if (cVar7 == '\0') {
                      cVar7 = FUN_14028eec0(lVar17);
                      lVar18 = lVar20;
                      if ((cVar7 == '\0') || (lVar18 = 0, *(longlong *)(lVar17 + 0x28) == 0)) {
LAB_140249a17:
                        bVar3 = bVar4;
                      }
                      else {
                        lVar21 = FUN_140253c2c(*(longlong *)(lVar17 + 0x28),local_250);
                        lVar18 = 1;
                        bVar3 = bVar5;
                        if (*(longlong *)(lVar21 + 0x10) == 0) goto LAB_140249a17;
                      }
                      if (lVar18 != 0) {
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_250);
                      }
                      bVar6 = false;
                      if (bVar3) {
                        uVar16 = FUN_1400a6e18();
                        cVar7 = FUN_1400a5fc8(uVar16,4);
                        if (cVar7 != '\0') goto LAB_14024b059;
                        local_138 = 0xf;
                        local_140 = 0;
                        local_150[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                        )0x0;
                        FUN_140004e60(local_150,"__&%@PL@%&__",0xc);
                        uVar16 = FUN_140253c2c(*(undefined8 *)(lVar17 + 0x28),local_250);
                        FUN_14008d238(&local_298,uVar16);
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_250);
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_150);
                        local_1b8 = 0xf;
                        local_1c0 = 0;
                        local_1d0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    )0x0;
                        FUN_140004e60(&local_1d0);
                        local_220 = 0;
                        local_218 = 0;
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                                  (&local_230,false,0);
                        FUN_140004e60(&local_230);
                        local_180 = 0;
                        local_178 = 0;
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                                  (&local_190,false,0);
                        FUN_140004e60(&local_190);
                        local_160 = 0;
                        local_158 = 0;
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                                  (local_170,false,0);
                        FUN_140004e60(local_170,&DAT_140360495);
                        if (local_290 - (longlong)local_298 >> 5 != 0) {
                          DAT_14040b7ac = DAT_14040b7ac + 0x4d;
                          if (&local_1d0 != local_298) {
                            FUN_140004d38(&local_1d0,local_298,0,0xffffffffffffffff);
                          }
                          if ((1 < (ulonglong)(local_290 - (longlong)local_298 >> 5)) &&
                             (&local_230 != local_298 + 0x20)) {
                            FUN_140004d38(&local_230,local_298 + 0x20,0,0xffffffffffffffff);
                          }
                          if ((2 < (ulonglong)(local_290 - (longlong)local_298 >> 5)) &&
                             (&local_190 != local_298 + 0x40)) {
                            FUN_140004d38(&local_190,local_298 + 0x40,0,0xffffffffffffffff);
                          }
                          if ((3 < (ulonglong)(local_290 - (longlong)local_298 >> 5)) &&
                             (local_170 != local_298 + 0x60)) {
                            FUN_140004d38(local_170,local_298 + 0x60,0,0xffffffffffffffff);
                          }
                        }
                        local_1a0 = 0;
                        local_198 = 0;
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                                  (local_1b0,false,0);
                        FUN_140004d38(local_1b0,&local_1d0,0,0xffffffffffffffff);
                        FUN_1401b4c10(local_210,local_1b0,0);
                        sVar10 = FUN_140292ca0(lVar17);
                        if (sVar10 == 0x1176) {
                          if (((*(byte *)(param_1 + 0x232) & 1) == 0) &&
                             (((*(char *)(param_1 + 0x221) == '\0' &&
                               (*(char *)(param_1 + 0x222) == '\0')) ||
                              ((*(byte *)(param_1 + 0x230) & 1) == 0)))) {
                            FUN_140004e60(local_210,
                                          "Only zombies can read this mess of slimy handprints!",
                                          0x34);
                          }
                          lVar20 = FUN_1400a6e70();
                          local_2a8 = 0;
                          local_2b0 = 1;
                          local_2b8 = 0;
                          lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,local_210,1);
                          if (lVar20 != 0) {
                            uVar16 = 0x3b5b3aff;
                            uVar19 = 0x42e48bff;
LAB_140249d56:
                            FUN_1402a5a0c(lVar20,uVar16,uVar19);
                          }
                        }
                        else {
                          lVar20 = FUN_1400a6e70();
                          local_2a8 = 0;
                          local_2b0 = 1;
                          local_2b8 = 0;
                          lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,local_210,1);
                          DAT_14040b7b0 = DAT_14040b7b0 + 263505.0;
                          if (lVar20 != 0) {
                            uVar16 = 0x22364aff;
                            uVar19 = 0x598fc4ff;
                            goto LAB_140249d56;
                          }
                        }
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_210);
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_1b0);
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_170);
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_190)
                        ;
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_230)
                        ;
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_1d0)
                        ;
                        FUN_14000bc94(&local_298);
                        goto LAB_14024b059;
                      }
                      uVar9 = *(ushort *)(lVar17 + 4);
                      lVar18 = FUN_1400a20d8();
                      if ((*(int *)((ulonglong)uVar9 * 0x378 + 4 + *(longlong *)(lVar18 + 8)) ==
                           0x58) && (*(longlong *)(lVar17 + 0x28) != 0)) {
                        lVar18 = FUN_140253bf0(*(longlong *)(lVar17 + 0x28),local_250);
                        bVar6 = true;
                        bVar3 = bVar5;
                        if (*(longlong *)(lVar18 + 0x10) == 0) goto LAB_140249de3;
                      }
                      else {
LAB_140249de3:
                        bVar3 = bVar4;
                      }
                      if (bVar6) {
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_250);
                      }
                      bVar6 = false;
                      if (bVar3) {
                        uVar16 = FUN_1400a6e18();
                        cVar7 = FUN_1400a5fc8(uVar16,4);
                        if (cVar7 != '\0') goto LAB_14024b059;
                        uVar16 = FUN_140253bf0(*(undefined8 *)(lVar17 + 0x28),local_1f0);
                        uVar16 = FUN_1401b4c10(local_250,uVar16,0);
                        lVar20 = FUN_1400a6e70();
                        local_2a8 = 0;
                        local_2b0 = 1;
                        local_2b8 = 0;
                        lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,uVar16,1);
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_250);
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    *)local_1f0);
                        if (lVar20 == 0) goto LAB_14024b059;
                        uVar16 = 0x22364aff;
                        uVar19 = 0x598fc4ff;
                      }
                      else {
                        sVar10 = FUN_140292ca0(lVar17);
                        if ((sVar10 == 0xddc) && (*(longlong *)(lVar17 + 0x28) != 0)) {
                          lVar18 = FUN_140253bf0(*(longlong *)(lVar17 + 0x28),local_250);
                          bVar6 = true;
                          bVar3 = bVar5;
                          if (*(longlong *)(lVar18 + 0x10) == 0) goto LAB_140249ec2;
                        }
                        else {
LAB_140249ec2:
                          bVar3 = bVar4;
                        }
                        if (bVar6) {
                          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    (local_250);
                        }
                        bVar6 = false;
                        if (!bVar3) {
                          cVar7 = FUN_14028f13c(lVar17);
                          if (((cVar7 == '\0') && (sVar10 = FUN_140292ca0(lVar17), sVar10 != 0xdc8))
                             || (*(longlong *)(lVar17 + 0x28) == 0)) {
LAB_140249fc5:
                            bVar3 = bVar4;
                          }
                          else {
                            lVar18 = FUN_140253bf0(*(longlong *)(lVar17 + 0x28),local_250);
                            bVar6 = true;
                            bVar3 = bVar5;
                            if (*(longlong *)(lVar18 + 0x10) == 0) goto LAB_140249fc5;
                          }
                          if (bVar6) {
                            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                      (local_250);
                          }
                          bVar6 = false;
                          if (bVar3) {
                            uVar16 = FUN_140253bf0(*(undefined8 *)(lVar17 + 0x28),local_1f0);
                            uVar16 = FUN_1401b4c10(local_250,uVar16,0);
                            lVar20 = FUN_1400a6e70();
                            local_2a8 = 0;
                            local_2b0 = 1;
                            local_2b8 = 0;
                            lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,uVar16,1);
                            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                      (local_250);
                            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                      ((basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                        *)local_1f0);
                            if (lVar20 != 0) {
                              FUN_1402a5a0c(lVar20,0x1e1e1eff,0xc8c8c8ff);
                              DAT_14040b7ac = DAT_14040b7ac + 0x34;
                            }
                            goto LAB_14024b059;
                          }
                          cVar7 = FUN_14028ef14(lVar17);
                          if ((cVar7 == '\0') || (*(longlong *)(lVar17 + 0x28) == 0)) {
LAB_14024a093:
                            bVar3 = bVar4;
                          }
                          else {
                            lVar18 = FUN_140253c2c(*(longlong *)(lVar17 + 0x28),local_250);
                            bVar6 = true;
                            bVar3 = bVar5;
                            if (*(longlong *)(lVar18 + 0x10) == 0) goto LAB_14024a093;
                          }
                          if (bVar6) {
                            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                      (local_250);
                          }
                          if (bVar3) {
                            uVar16 = FUN_140253c2c(*(undefined8 *)(lVar17 + 0x28),local_250);
                            FUN_1400313b0(local_210,uVar16,"\nStatus: ");
                            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                      (local_250);
                            if ((*(byte *)(lVar17 + 8) >> 6 & 1) == 0) {
                              uVar16 = 0xb;
                              pcVar24 = "`4Offline``";
                            }
                            else {
                              DAT_14040b7ac = DAT_14040b7ac + 0x36;
                              uVar16 = 6;
                              pcVar24 = "Online";
                            }
                            FUN_140014ac4(local_210,pcVar24,uVar16);
                            uVar16 = FUN_1401b4c10(local_1f0,local_210,0);
                            lVar20 = FUN_1400a6e70();
                            local_2a8 = 0;
                            local_2b0 = 1;
                            local_2b8 = 0;
                            lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,uVar16,1);
                            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                      ((basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                        *)local_1f0);
                            if (lVar20 != 0) {
                              FUN_1402a5a0c(lVar20,0x1d6b21ff,0x23b12aff);
                            }
                            goto LAB_140249464;
                          }
                          if (*(byte *)(param_1 + 0x31d) < 5) {
                            sVar10 = FUN_140292ca0(lVar17);
                            if ((sVar10 == 0x656) &&
                               (*(uint *)(param_1 + 0x304) != (uint)*(ushort *)(lVar17 + 0xc))) {
                              DAT_14040b7ac =
                                   DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
                              if ((*(longlong *)(lVar17 + 0x28) == 0) ||
                                 (*(char *)(*(longlong *)(lVar17 + 0x28) + 0x78) ==
                                  *(char *)(param_1 + 0x31d))) goto LAB_14024b059;
                              uVar23 = (uint)*(ushort *)(lVar17 + 0xc);
LAB_14024a1db:
                              *(uint *)(param_1 + 0x304) = uVar23;
                            }
                            else {
                              if (4 < *(byte *)(param_1 + 0x31d)) goto LAB_14024a2a2;
                              sVar10 = FUN_140292ca0(lVar17);
                              if ((sVar10 == 0x1768) &&
                                 (uVar23 = (uint)*(ushort *)(lVar17 + 0xc),
                                 *(uint *)(param_1 + 0x304) != (uint)*(ushort *)(lVar17 + 0xc))) {
                                if ((*(longlong *)(lVar17 + 0x28) == 0) ||
                                   (*(char *)(*(longlong *)(lVar17 + 0x28) + 0x78) ==
                                    *(char *)(param_1 + 0x31d))) goto LAB_14024b059;
                              }
                              else {
                                if ((4 < *(byte *)(param_1 + 0x31d)) ||
                                   (((sVar10 = FUN_140292ca0(lVar17), sVar10 != 0x67a &&
                                     (sVar10 = FUN_140292ca0(lVar17), sVar10 != 0x176e)) ||
                                    (uVar23 = (uint)*(ushort *)(lVar17 + 0xc),
                                    *(uint *)(param_1 + 0x304) == uVar23)))) goto LAB_14024a2a2;
                                if ((*(longlong *)(lVar17 + 0x28) == 0) ||
                                   (*(char *)(*(longlong *)(lVar17 + 0x28) + 0x78) !=
                                    *(char *)(param_1 + 0x31d))) goto LAB_14024b059;
                              }
                              *(uint *)(param_1 + 0x304) = uVar23;
                            }
                          }
                          else {
LAB_14024a2a2:
                            sVar10 = FUN_140292ca0(lVar17);
                            if ((((sVar10 != 0x1260) ||
                                 (cVar7 = FUN_14025c254(param_1 + 0x358,0x6a6), cVar7 == '\0')) ||
                                (*(char *)(param_1 + 0x388) != '\0')) ||
                               (*(uint *)(param_1 + 0x304) == (uint)*(ushort *)(lVar17 + 0xc))) {
                              sVar10 = FUN_140292ca0(lVar17);
                              if ((((sVar10 == 0x1284) && (*(char *)(param_1 + 0x38b) != '\0')) &&
                                  (uVar23 = (uint)*(ushort *)(lVar17 + 0xc),
                                  *(uint *)(param_1 + 0x304) != uVar23)) ||
                                 (((sVar10 = FUN_140292ca0(lVar17), sVar10 == 0x1272 &&
                                   (uVar23 = (uint)*(ushort *)(lVar17 + 0xc),
                                   *(uint *)(param_1 + 0x304) != uVar23)) ||
                                  (((sVar10 = FUN_140292ca0(lVar17), sVar10 == 0x1286 &&
                                    (uVar23 = (uint)*(ushort *)(lVar17 + 0xc),
                                    *(uint *)(param_1 + 0x304) != uVar23)) ||
                                   ((((sVar10 = FUN_140292ca0(lVar17), sVar10 == 0x1264 &&
                                      (cVar7 = FUN_14025c254(param_1 + 0x358,0x6a2), cVar7 != '\0'))
                                     && (*(char *)(param_1 + 0x389) == '\0')) &&
                                    (uVar23 = (uint)*(ushort *)(lVar17 + 0xc),
                                    *(uint *)(param_1 + 0x304) != uVar23)))))))) goto LAB_14024a1db;
                              cVar7 = FUN_14028ec90(lVar17);
                              if ((cVar7 == '\0') || (*(longlong *)(lVar17 + 0x28) == 0)) {
                                cVar7 = FUN_14028eff4(lVar17);
                                if (cVar7 != '\0') {
                                  if ((*(uint *)(param_1 + 0x30c) != (uint)*(ushort *)(lVar17 + 0xc)
                                      ) && (*(uint *)(param_1 + 0x304) !=
                                            (uint)*(ushort *)(lVar17 + 0xc))) {
                                    uVar16 = FUN_1400a6e70();
                                    FUN_1401a98c0(uVar16,lVar17);
                                    *(uint *)(param_1 + 0x304) = (uint)*(ushort *)(lVar17 + 0xc);
                                  }
                                  goto LAB_14024b059;
                                }
                                sVar10 = FUN_140292ca0(lVar17);
                                if (sVar10 == 0xee0) {
                                  if (*(uint *)(param_1 + 0x304) != (uint)*(ushort *)(lVar17 + 0xc))
                                  {
                                    uVar16 = FUN_1400a6e70();
                                    FUN_1401a98c0(uVar16,lVar17);
                                    *(uint *)(param_1 + 0x304) = (uint)*(ushort *)(lVar17 + 0xc);
                                    DAT_14040b7b0 = DAT_14040b7b0 + 225054.0;
                                  }
                                  goto LAB_14024b059;
                                }
                                sVar10 = FUN_140292ca0(lVar17);
                                if ((((((sVar10 == 0x5e4) ||
                                       (sVar10 = FUN_140292ca0(lVar17), sVar10 == 0x700)) ||
                                      (sVar10 = FUN_140292ca0(lVar17), sVar10 == 0xbb2)) ||
                                     (((sVar10 = FUN_140292ca0(lVar17), sVar10 == 0x2248 ||
                                       (sVar10 = FUN_140292ca0(lVar17), sVar10 == 0x224a)) ||
                                      ((sVar10 = FUN_140292ca0(lVar17), sVar10 == 0x224c ||
                                       ((sVar10 = FUN_140292ca0(lVar17), sVar10 == 0x224e ||
                                        (sVar10 = FUN_140292ca0(lVar17), sVar10 == 0x2250)))))))) ||
                                    ((sVar10 = FUN_140292ca0(lVar17), sVar10 == 0x2252 ||
                                     ((((sVar10 = FUN_140292ca0(lVar17), sVar10 == 0x2254 ||
                                        (sVar10 = FUN_140292ca0(lVar17), sVar10 == 0x2256)) ||
                                       (sVar10 = FUN_140292ca0(lVar17), sVar10 == 0x2258)) ||
                                      (sVar10 = FUN_140292ca0(lVar17), sVar10 == 0xc8c)))))) &&
                                   (*(uint *)(param_1 + 0x304) != (uint)*(ushort *)(lVar17 + 0xc)))
                                {
                                  *(uint *)(param_1 + 0x304) = (uint)*(ushort *)(lVar17 + 0xc);
                                  uVar16 = FUN_1400a6e70();
                                  FUN_1401a98c0(uVar16,lVar17);
                                  goto LAB_14024b059;
                                }
                                if ((((*(char *)(param_1 + 0x221) == '\0') &&
                                     (*(char *)(param_1 + 0x222) == '\0')) ||
                                    ((*(byte *)(param_1 + 0x230) & 1) == 0)) &&
                                   (((sVar10 = FUN_140292ca0(lVar17), sVar10 == 0x1ac ||
                                     (sVar10 = FUN_140292ca0(lVar17), sVar10 == 0x1ae)) &&
                                    (*(uint *)(param_1 + 0x304) != (uint)*(ushort *)(lVar17 + 0xc)))
                                   )) {
                                  FUN_140246154(param_1,lVar17);
                                }
                                else {
                                  if ((((*(char *)(param_1 + 0x221) != '\0') ||
                                       (*(char *)(param_1 + 0x222) != '\0')) &&
                                      ((*(byte *)(param_1 + 0x230) & 1) != 0)) ||
                                     (((uVar9 = *(ushort *)(lVar17 + 4), lVar20 = FUN_1400a20d8(),
                                       *(int *)((ulonglong)uVar9 * 0x378 + 4 +
                                               *(longlong *)(lVar20 + 8)) != 0x5e ||
                                       (*(uint *)(param_1 + 0x304) ==
                                        (uint)*(ushort *)(lVar17 + 0xc))) ||
                                      ((*(byte *)(lVar17 + 8) >> 6 & 1) != 0)))) {
                                    if ((((*(char *)(param_1 + 0x221) == '\0') &&
                                         (*(char *)(param_1 + 0x222) == '\0')) ||
                                        ((*(byte *)(param_1 + 0x230) & 1) == 0)) &&
                                       (sVar10 = FUN_140292ca0(lVar17), sVar10 == 0xcc6)) {
                                      uVar16 = FUN_1400a2050();
                                      uVar14 = FUN_1400077e8(uVar16);
                                      uVar23 = FUN_140008a88(uVar14);
                                      if (((*(uint *)(lVar17 + 0x3c) <= uVar23) &&
                                          (fVar25 = (float)FUN_14028ffcc(lVar17), 1.0 <= fVar25)) &&
                                         ((DAT_14040b7b8 - DAT_14040b7c4 * 0.5) * 3.0 * 0.25 <
                                          *(float *)(param_1 + 0x19c) -
                                          *(float *)(param_1 + 0x1a8) * 0.5)) {
                                        uVar16 = FUN_1400a6e70();
                                        FUN_1401a98c0(uVar16,lVar17);
                                        fVar25 = (DAT_14040b818 - DAT_14040b824 * 0.5) * 0.5;
                                        *(float *)(param_1 + 0x19c) =
                                             *(float *)(param_1 + 0x1a8) * 0.5 + fVar25;
                                        *(float *)(param_1 + 0x1a4) =
                                             fVar25 + *(float *)(param_1 + 0x1a8);
                                        goto LAB_14024b059;
                                      }
                                    }
                                    if ((((*(char *)(param_1 + 0x221) == '\0') &&
                                         (*(char *)(param_1 + 0x222) == '\0')) ||
                                        ((*(byte *)(param_1 + 0x230) & 1) == 0)) &&
                                       (sVar10 = FUN_140292ca0(lVar17), sVar10 == 0xda8)) {
                                      uVar16 = FUN_1400a2050();
                                      uVar14 = FUN_1400077e8(uVar16);
                                      uVar23 = FUN_140008a88(uVar14);
                                      if (((*(uint *)(lVar17 + 0x3c) <= uVar23) &&
                                          (fVar25 = (float)FUN_14028ffcc(lVar17), 1.0 <= fVar25)) &&
                                         ((*(uint *)(param_1 + 0x304) !=
                                           (uint)*(ushort *)(lVar17 + 0xc) &&
                                          ((*(float *)(param_1 + 0x18c) -
                                            *(float *)(param_1 + 0x198) * 0.5 != 0.0 ||
                                           (*(float *)(param_1 + 0x19c) -
                                            *(float *)(param_1 + 0x1a8) * 0.5 != 0.0)))))) {
                                        uVar16 = FUN_1400a6e70();
                                        FUN_1401a98c0(uVar16,lVar17);
                                        goto LAB_14024af4e;
                                      }
                                    }
                                    sVar10 = FUN_140292ca0(lVar17);
                                    if (sVar10 == 0x147c) {
                                      if (DAT_14040b7b0 < 34.7973) {
                                        DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
                                      }
                                      if (((*(byte *)(lVar17 + 8) >> 6 & 1) != 0) &&
                                         (iVar15 = FUN_140253ba8(lVar17), iVar15 == 0)) {
                                        uVar16 = std::
                                                 basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                 ::
                                                 basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                           (local_f0,"audio/plastic_ghost.wav");
                                        FUN_1402448a4(param_1,uVar16);
                                        FUN_140292ab0(lVar17,4000);
                                      }
                                    }
                                    goto LAB_14024b059;
                                  }
                                  uVar16 = FUN_1400a6e70();
                                  FUN_1401a98c0(uVar16,lVar17);
                                  iVar15 = FUN_1402d3d58();
                                  if (iVar15 % 100 == 0x21) {
                                    DAT_14040b7b0 = DAT_14040b7b0 + (float)(int)DAT_14040b7a8;
                                  }
                                }
LAB_14024af4e:
                                *(uint *)(param_1 + 0x304) = (uint)*(ushort *)(lVar17 + 0xc);
                                goto LAB_14024b059;
                              }
                              if ((*(byte *)(*(longlong *)(lVar17 + 0x28) + 9) & 8) == 0) {
LAB_14024a3fd:
                                bVar5 = bVar4;
                              }
                              else {
                                lVar18 = FUN_1400a6e70();
                                cVar7 = FUN_1402928b8(lVar17,*(undefined4 *)(param_1 + 0x1e4),
                                                      *(undefined8 *)(lVar18 + 0x128));
                                if (cVar7 != '\0') goto LAB_14024a3fd;
                              }
                              lVar18 = FUN_140253bf0(*(undefined8 *)(lVar17 + 0x28),local_250);
                              lVar18 = *(longlong *)(lVar18 + 0x10);
                              std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                              ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                        (local_250);
                              if (lVar18 == 0) {
                                lVar18 = FUN_140253c2c(*(undefined8 *)(lVar17 + 0x28),local_110);
                                lVar18 = *(longlong *)(lVar18 + 0x10);
                                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ::~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                          (local_110);
                                if (lVar18 != 0) {
                                  if (!bVar5) {
                                    std::
                                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    ::
                                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                              (local_250,"__&%@PL@%&__");
                                    uVar16 = FUN_140253c2c(*(undefined8 *)(lVar17 + 0x28),local_110)
                                    ;
                                    FUN_14008d238(&local_1d0,uVar16);
                                    std::
                                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    ::
                                    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                              (local_110);
                                    std::
                                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    ::
                                    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                              (local_250);
                                    std::
                                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    ::
                                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                              (local_1b0,"");
                                    std::
                                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    ::
                                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                              ((basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                *)local_1f0,"");
                                    std::
                                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    ::
                                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                              (local_130,"");
                                    DAT_14040b7ac = DAT_14040b7ac + 1;
                                    std::
                                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    ::
                                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                              (local_b0,"");
                                    pbVar22 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                               *)CONCAT71(uStack_1cf,local_1d0);
                                    if (local_1c8 - (longlong)pbVar22 >> 5 != 0) {
                                      if (local_1b0 != pbVar22) {
                                        FUN_140004d38(local_1b0,pbVar22,0,0xffffffffffffffff);
                                        pbVar22 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)CONCAT71(uStack_1cf,local_1d0);
                                      }
                                      if ((1 < (ulonglong)(local_1c8 - (longlong)pbVar22 >> 5)) &&
                                         ((basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                           *)local_1f0 != pbVar22 + 0x20)) {
                                        FUN_140004d38(local_1f0,pbVar22 + 0x20,0,0xffffffffffffffff)
                                        ;
                                        pbVar22 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)CONCAT71(uStack_1cf,local_1d0);
                                      }
                                      if ((2 < (ulonglong)(local_1c8 - (longlong)pbVar22 >> 5)) &&
                                         (local_130 != pbVar22 + 0x40)) {
                                        FUN_140004d38(local_130,pbVar22 + 0x40,0,0xffffffffffffffff)
                                        ;
                                        pbVar22 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)CONCAT71(uStack_1cf,local_1d0);
                                      }
                                      if ((3 < (ulonglong)(local_1c8 - (longlong)pbVar22 >> 5)) &&
                                         (local_b0 != pbVar22 + 0x60)) {
                                        FUN_140004d38(local_b0,pbVar22 + 0x60,0,0xffffffffffffffff);
                                      }
                                    }
                                    local_180 = 0;
                                    local_178 = 0;
                                    std::
                                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    ::_Tidy(&local_190,false,0);
                                    FUN_140004d38(&local_190,local_1b0,0,0xffffffffffffffff);
                                    cVar7 = FUN_1401f34a4(&local_190,&DAT_1403604c7);
                                    if (cVar7 != '\0') {
                                      if (DAT_14040b7b0 < 25.9911) {
                                        DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
                                      }
                                      uVar16 = FUN_14001fda8(local_f0,&DAT_140360654,&local_190);
                                      uVar16 = FUN_1400313b0(local_70,uVar16,&DAT_14036063c);
                                      lVar20 = FUN_1400a6e70();
                                      local_2a8 = 0;
                                      local_2b0 = 1;
                                      local_2b8 = 0;
                                      lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,uVar16,1);
                                      std::
                                      basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                      ::
                                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                (local_70);
                                      std::
                                      basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                      ::
                                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                (local_f0);
                                    }
                                    std::
                                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    ::
                                    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                              (&local_190);
                                    std::
                                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    ::
                                    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                              (local_b0);
                                    std::
                                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    ::
                                    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                              (local_130);
                                    std::
                                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    ::
                                    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                              ((basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                *)local_1f0);
                                    std::
                                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    ::
                                    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                              (local_1b0);
                                    pbVar22 = &local_1d0;
                                    goto LAB_14024a9fa;
                                  }
                                  std::
                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                            (local_250,"`w<Locked>``");
                                  lVar20 = FUN_1400a6e70();
                                  local_2a8 = 0;
                                  local_2b0 = 1;
                                  local_2b8 = 0;
                                  lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,local_250,1);
                                  std::
                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                            (local_250);
                                }
                              }
                              else {
                                DAT_14040b7b0 = DAT_14040b7b0 + 48120.8;
                                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                          ((basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                            *)local_1f0,"__&%@PL@%&__");
                                uVar16 = FUN_140253bf0(*(undefined8 *)(lVar17 + 0x28),local_250);
                                FUN_14008d238(&local_298,uVar16);
                                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ::~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                          (local_250);
                                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ::~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                          ((basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                            *)local_1f0);
                                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                          (local_210,"");
                                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                          (local_d0,"");
                                DAT_14040b7ac = DAT_14040b7ac + 1;
                                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                          (local_170,"");
                                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                          (local_150,"");
                                if (local_290 - (longlong)local_298 >> 5 != 0) {
                                  if (local_210 != local_298) {
                                    FUN_140004d38(local_210,local_298,0,0xffffffffffffffff);
                                  }
                                  if (1 < (ulonglong)(local_290 - (longlong)local_298 >> 5)) {
                                    iVar15 = FUN_1402d3d58();
                                    if (iVar15 % 100 == 0x61) {
                                      DAT_14040b7b0 = DAT_14040b7b0 + (float)(int)DAT_14040b7a8;
                                    }
                                    if (local_d0 != local_298 + 0x20) {
                                      FUN_140004d38(local_d0,local_298 + 0x20,0,0xffffffffffffffff);
                                    }
                                  }
                                  if ((2 < (ulonglong)(local_290 - (longlong)local_298 >> 5)) &&
                                     (local_170 != local_298 + 0x40)) {
                                    FUN_140004d38(local_170,local_298 + 0x40,0,0xffffffffffffffff);
                                  }
                                  if ((3 < (ulonglong)(local_290 - (longlong)local_298 >> 5)) &&
                                     (local_150 != local_298 + 0x60)) {
                                    FUN_140004d38(local_150,local_298 + 0x60,0,0xffffffffffffffff);
                                  }
                                }
                                local_220 = 0;
                                local_218 = 0;
                                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ::_Tidy(&local_230,false,0);
                                FUN_140004d38(&local_230,local_210,0,0xffffffffffffffff);
                                cVar7 = FUN_1401f34a4(&local_230,&DAT_1403604ae);
                                if (cVar7 != '\0') {
                                  uVar16 = FUN_14001fda8(local_110,&DAT_1403605f4,&local_230);
                                  uVar16 = FUN_1400313b0(local_90,uVar16,&DAT_1403605dc);
                                  lVar20 = FUN_1400a6e70();
                                  local_2a8 = 0;
                                  local_2b0 = 1;
                                  local_2b8 = 0;
                                  lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,uVar16,1);
                                  std::
                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                            (local_90);
                                  std::
                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                            (local_110);
                                }
                                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ::~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                          (&local_230);
                                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ::~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                          (local_150);
                                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ::~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                          (local_170);
                                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ::~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                          (local_d0);
                                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ::~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                          (local_210);
                                pbVar22 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                           *)&local_298;
LAB_14024a9fa:
                                FUN_14000bc94(pbVar22);
                              }
                              uVar9 = *(ushort *)(lVar17 + 4);
                              lVar18 = FUN_1400a20d8();
                              if ((*(int *)((ulonglong)uVar9 * 0x378 + 4 + *(longlong *)(lVar18 + 8)
                                           ) == 0x1a) ||
                                 ((uVar9 = *(ushort *)(lVar17 + 4), lVar18 = FUN_1400a20d8(),
                                  *(int *)((ulonglong)uVar9 * 0x378 + 4 + *(longlong *)(lVar18 + 8))
                                  == 0x2b &&
                                  (lVar18 = FUN_1401b4b9c(), 6 < *(int *)(lVar18 + 0x140))))) {
                                if (((uint)*(ushort *)(lVar17 + 0xc) != *(uint *)(param_1 + 0x304))
                                   && (*(uint *)(param_1 + 0x304) != 0xfffffffe)) {
                                  *(uint *)(param_1 + 0x304) = (uint)*(ushort *)(lVar17 + 0xc);
                                  DAT_14040b7ac = DAT_14040b7ac + 1;
                                  FUN_140245e84(param_1,lVar17,1);
                                }
                              }
                              if (lVar20 == 0) goto LAB_14024b059;
                              if (bVar5) {
                                uVar16 = 0x5245b5ff;
                                uVar19 = 0x1a05b9ff;
                              }
                              else {
                                uVar16 = 0x7e1e84ff;
                                uVar19 = 0xd733e1ff;
                              }
                              goto LAB_14024978a;
                            }
                            *(uint *)(param_1 + 0x304) = (uint)*(ushort *)(lVar17 + 0xc);
                            DAT_14040b7ac =
                                 DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
                          }
                          uVar16 = FUN_1400a6e70();
                          FUN_1401a98c0(uVar16,lVar17);
                          goto LAB_14024b059;
                        }
                        DAT_14040b7b0 = DAT_14040b7b0 + 52504.5;
                        uVar16 = FUN_1400a6e18();
                        cVar7 = FUN_1400a5fc8(uVar16,4);
                        if (cVar7 != '\0') goto LAB_14024b059;
                        uVar16 = FUN_140253bf0(*(undefined8 *)(lVar17 + 0x28),local_1f0);
                        uVar16 = FUN_1401b4c10(local_250,uVar16,0);
                        lVar20 = FUN_1400a6e70();
                        local_2a8 = 0;
                        local_2b0 = 1;
                        local_2b8 = 0;
                        lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,uVar16,1);
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_250);
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    *)local_1f0);
                        if (lVar20 == 0) goto LAB_14024b059;
                        uVar16 = 0x26221aff;
                        uVar19 = 0x64c8ffff;
                      }
                    }
                    else {
                      sVar10 = FUN_140292ca0();
                      if ((sVar10 == 0x12fa) && (*(char *)(param_1 + 0x31c) == '\0')) {
                        local_218 = 0xf;
                        local_220 = 0;
                        local_230 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    )0x0;
                        FUN_140004e60(&local_230,"This only works during `2Balloon Warz``",0x27);
                        lVar20 = FUN_1400a6e70();
                        local_2a8 = 0;
                        local_2b0 = 1;
                        local_2b8 = 0;
                        lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,&local_230,1);
                        pbVar22 = &local_230;
                      }
                      else {
                        DAT_14040b7ac = DAT_14040b7ac + 1;
                        lVar20 = FUN_1400a6e70();
                        uVar16 = FUN_140290a64(lVar17,local_250,*(undefined4 *)(param_1 + 0x1e4),
                                               *(undefined8 *)(lVar20 + 0x128));
                        lVar20 = FUN_1400a6e70();
                        local_2a8 = 0;
                        local_2b0 = 1;
                        local_2b8 = 0;
                        lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,uVar16,1);
                        pbVar22 = local_250;
                      }
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(pbVar22);
                      if (lVar20 == 0) goto LAB_14024b059;
                      uVar16 = 0x404040ff;
                      uVar19 = 0x969696ff;
                    }
                  }
                }
                else {
                  lVar20 = FUN_1400a6e70();
                  uVar16 = FUN_140290f18(lVar17,local_250,*(undefined4 *)(param_1 + 0x1e4),
                                         *(undefined8 *)(lVar20 + 0x128));
                  lVar20 = FUN_1400a6e70();
                  local_2a8 = 0;
                  local_2b0 = 1;
                  local_2b8 = 0;
                  lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,uVar16,1);
                  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_250);
                  if (lVar20 == 0) goto LAB_14024b059;
                  uVar16 = 0x345f41ff;
                  uVar19 = 0x4ea168ff;
                }
              }
LAB_14024978a:
              FUN_1402a5a0c(lVar20,uVar16,uVar19);
              goto LAB_14024b059;
            }
            DAT_14040b7ac = DAT_14040b7ac + 1;
            FUN_140291c98(lVar17,local_210);
            if (local_200 != 0) {
              DAT_14040b7b0 = DAT_14040b7b0 + 127038.0;
              lVar20 = FUN_1400a6e70();
              local_2a8 = 0;
              local_2b0 = 1;
              local_2b8 = 0;
              lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,local_210,1);
              DAT_14040b7ac = DAT_14040b7ac + 1;
              if (lVar20 != 0) {
                FUN_1402a5a0c(lVar20,0xe2b78a80,0xc3ff78ff);
              }
            }
          }
        }
      }
    }
LAB_140249464:
    pbVar22 = local_210;
  }
  else {
    lVar20 = FUN_1400a6e70();
    FUN_140290120(lVar17,local_1b0,*(undefined4 *)(param_1 + 0x1e4),*(undefined8 *)(lVar20 + 0x128))
    ;
    bVar1 = *(byte *)(lVar17 + 0xb);
    bVar2 = *(byte *)(lVar17 + 10);
    lVar20 = FUN_1401b4bb8();
    lVar20 = (longlong)(int)(*(int *)(lVar20 + 8) * (bVar1 + 1) + (uint)bVar2) * 0x80 +
             *(longlong *)(lVar20 + 0x18);
    if (lVar20 != 0) {
      uVar8 = FUN_140292ca0(lVar20);
      cVar7 = FUN_14027d1e8(uVar8);
      if (cVar7 == '\0') {
        uVar8 = FUN_140292ca0(lVar17);
        cVar7 = FUN_14027d224(uVar8);
        if (cVar7 != '\0') {
          uVar8 = FUN_140292ca0(lVar20);
          cVar7 = FUN_14027d1d8(uVar8);
          if (cVar7 != '\0') {
            FUN_140014ac4(local_1b0,"\nA root is growing...",0x15);
          }
        }
      }
      else {
        lVar18 = FUN_1400a6e70();
        uVar16 = FUN_1402903f4(lVar20,local_1f0,*(undefined4 *)(param_1 + 0x1e4),
                               *(undefined8 *)(lVar18 + 0x128));
        uVar16 = FUN_1400118c4(local_250,&DAT_1403605bc,uVar16);
        FUN_1400149a8(local_1b0,uVar16,0,0xffffffffffffffff);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_250);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_1f0);
      }
    }
    lVar20 = FUN_1400a6e70();
    local_2a8 = 0;
    local_2b0 = 1;
    local_2b8 = 0;
    lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,local_1b0,1);
    if (lVar20 != 0) {
      DAT_14040b7ac = DAT_14040b7ac + 1;
      FUN_1402a5a0c(lVar20,0x345f41ff,0x4ea168ff);
    }
    sVar10 = *(short *)(param_1 + 0x342);
    if ((((sVar10 == 0x382) || (sVar10 == 0x726)) || (sVar10 == 0x7ae)) &&
       ((cVar7 = FUN_1400b7a10(param_1 + 0x3c8), cVar7 != '\0' &&
        (*(longlong *)(lVar17 + 0x28) != 0)))) {
      uVar9 = FUN_140292ca0(lVar17);
      uVar16 = FUN_1400a20d8();
      iVar15 = FUN_14027b008(uVar16,uVar9 - 1);
      uVar16 = FUN_1400a20d8();
      lVar20 = FUN_140278860(uVar16,iVar15 + 1);
      iVar15 = *(int *)(lVar20 + 0xd0);
      iVar11 = FUN_1402970b0(*(undefined8 *)(lVar17 + 0x28));
      if (iVar15 - iVar11 < 0) {
        uVar16 = FUN_1400a6e70();
        FUN_1401a9668(uVar16,lVar17,0x12);
        *(float *)(param_1 + 0x150) = *(float *)(param_1 + 0x15c) * 0.5 + 0.2;
        *(float *)(param_1 + 0x158) = *(float *)(param_1 + 0x15c) + 0.2;
      }
    }
    else if ((((*(short *)(param_1 + 0x342) == 0x139e) || (*(short *)(param_1 + 0x342) == 0x145c))
             && (((cVar7 = FUN_1400b7a10(param_1 + 0x3c8), cVar7 != '\0' &&
                  (*(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5 != 0.0)) &&
                 (*(char *)(param_1 + 0x184) != '\0')))) &&
            (((cVar7 = Tile_IsPlantedTree(lVar17), cVar7 != '\0' &&
              (*(longlong *)(lVar17 + 0x28) != 0)) && ((*(byte *)(lVar17 + 8) >> 2 & 1) == 0)))) {
      DAT_14040b7ac = DAT_14040b7ac + 1;
      lVar20 = FUN_1400a6e70();
      iVar15 = *(int *)(lVar20 + 0x1f0);
      uVar16 = FUN_1400a20d8();
      uVar16 = FUN_1402788a8(uVar16,iVar15);
      uVar19 = FUN_1400a6e70();
      cVar7 = FUN_1401ab618(uVar19,uVar16);
      if (cVar7 != '\0') {
        uVar8 = FUN_140292ca0(lVar17);
        uVar16 = FUN_1400a20d8();
        iVar12 = FUN_14027b008(uVar16,uVar8);
        uVar16 = FUN_1400a20d8();
        lVar20 = FUN_140278860(uVar16,iVar12);
        DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
        iVar11 = *(int *)(lVar20 + 0xd0);
        iVar13 = FUN_1402970b0(*(undefined8 *)(lVar17 + 0x28));
        if ((0 < iVar11 - iVar13) && (iVar12 != iVar15)) {
          uVar16 = FUN_1400a6e70();
          FUN_1401a9668(uVar16,lVar17,iVar15);
        }
      }
    }
    pbVar22 = local_1b0;
  }
LAB_14024b04e:
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(pbVar22);
LAB_14024b059:
  uVar16 = FUN_1400a6e70();
  uVar16 = FUN_1401a9618(uVar16);
  uVar19 = FUN_1401b4b64();
  lVar20 = FUN_14025682c(uVar19,lVar17,uVar16);
  if (lVar20 != 0) {
    uVar16 = FUN_1400a6e70();
    uVar16 = FUN_1401a9618(uVar16);
    uVar19 = FUN_1401b4b64();
    lVar20 = FUN_14025682c(uVar19,lVar17,uVar16);
    uVar16 = FUN_1400a6e18();
    cVar7 = FUN_1400a5fc8(uVar16,0x100);
    if (cVar7 == '\0') {
      iVar15 = *(int *)(lVar20 + 0x3cc);
      DAT_14040b7b0 = DAT_14040b7b0 + 5.0;
      if (0 < iVar15) {
        uVar16 = FUN_1400a20d8();
        lVar18 = FUN_140278860(uVar16,iVar15);
        if (lVar18 != 0) {
          uVar16 = FUN_1402536cc(local_250,lVar18 + 0x10);
          uVar19 = FUN_1401b58a8(lVar20,local_90);
          uVar19 = FUN_1400118c4(local_110,"Player ",uVar19);
          uVar19 = FUN_1400313b0(local_70,uVar19,"\nSelling `2");
          uVar16 = FUN_14006b57c(local_f0,uVar19,uVar16);
          FUN_1400313b0(local_1b0,uVar16,"``\n`5");
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_f0);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_70);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_110);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_90);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_250);
          uVar23 = (int)*(uint *)(lVar20 + 0x3d0) >> 0x1f;
          iVar15 = (*(uint *)(lVar20 + 0x3d0) ^ uVar23) - uVar23;
          if (*(char *)(lVar20 + 0x3d4) == '\0') {
            uVar16 = FUN_140031558(local_130,iVar15);
            uVar16 = FUN_1400313b0(local_1f0,uVar16," per World Lock.``");
            FUN_1400149a8(local_1b0,uVar16,0,0xffffffffffffffff);
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                      ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_1f0)
            ;
          }
          else {
            uVar16 = FUN_140031558(local_130,iVar15);
            uVar16 = FUN_1400313b0(local_1f0,uVar16," World Locks each.``");
            FUN_1400149a8(local_1b0,uVar16,0,0xffffffffffffffff);
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                      ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_1f0)
            ;
          }
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_130);
          if (local_1a0 != 0) {
            lVar20 = FUN_1400a6e70();
            local_2a8 = 1;
            local_2b0 = 1;
            local_2b8 = 0;
            lVar20 = FUN_1402a3dc8(lVar20 + 0x188,lVar17,local_1b0,1);
            if (lVar20 != 0) {
              FUN_1402a5a0c(lVar20,0x72c6fff,0x7d9ffff);
            }
          }
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_1b0);
        }
      }
    }
  }
  uVar9 = *(ushort *)(lVar17 + 4);
  lVar20 = FUN_1400a20d8();
  if ((((*(int *)((ulonglong)uVar9 * 0x378 + 4 + *(longlong *)(lVar20 + 8)) != 0x1a) &&
       ((uVar9 = *(ushort *)(lVar17 + 4), lVar20 = FUN_1400a20d8(),
        *(int *)((ulonglong)uVar9 * 0x378 + 4 + *(longlong *)(lVar20 + 8)) != 0x2b ||
        (lVar20 = FUN_1401b4b9c(), *(int *)(lVar20 + 0x140) < 7)))) &&
      ((sVar10 = FUN_140292ca0(lVar17), sVar10 != 0x5e4 &&
       ((((sVar10 = FUN_140292ca0(lVar17), sVar10 != 0x67a &&
          (sVar10 = FUN_140292ca0(lVar17), sVar10 != 0x176e)) &&
         (sVar10 = FUN_140292ca0(lVar17), sVar10 != 0x656)) &&
        ((sVar10 = FUN_140292ca0(lVar17), sVar10 != 0x1768 &&
         (sVar10 = FUN_140292ca0(lVar17), sVar10 != 0x658)))))))) &&
     ((((sVar10 = FUN_140292ca0(lVar17), sVar10 != 0x700 &&
        ((cVar7 = FUN_14028eff4(lVar17), cVar7 == '\0' &&
         (sVar10 = FUN_140292ca0(lVar17), sVar10 != 0x1ac)))) &&
       (sVar10 = FUN_140292ca0(lVar17), sVar10 != 0x1ae)) &&
      ((((((sVar10 = FUN_140292ca0(lVar17), sVar10 != 0xc8c &&
           (sVar10 = FUN_140292ca0(lVar17), sVar10 != 0xda8)) &&
          (sVar10 = FUN_140292ca0(lVar17), sVar10 != 0xee0)) &&
         ((uVar9 = *(ushort *)(lVar17 + 4), lVar20 = FUN_1400a20d8(),
          *(int *)((ulonglong)uVar9 * 0x378 + 4 + *(longlong *)(lVar20 + 8)) != 0x5e &&
          (sVar10 = FUN_140292ca0(lVar17), sVar10 != 0x1272)))) &&
        (sVar10 = FUN_140292ca0(lVar17), sVar10 != 0x1284)) &&
       (((sVar10 = FUN_140292ca0(lVar17), sVar10 != 0x1260 &&
         (sVar10 = FUN_140292ca0(lVar17), sVar10 != 0x1264)) &&
        (sVar10 = FUN_140292ca0(lVar17), sVar10 != 0x1286)))))))) {
    *(undefined4 *)(param_1 + 0x304) = 0xffffffff;
  }
  return;
}
