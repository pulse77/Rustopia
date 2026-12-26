void FUN_140211e7c(longlong param_1)
{
  ulonglong *puVar1;
  int iVar2;
  char cVar3;
  uint uVar4;
  undefined4 uVar5;
  undefined8 uVar6;
  longlong lVar7;
  undefined8 *puVar8;
  undefined8 *puVar9;
  undefined4 *puVar10;
  longlong *plVar11;
  int *piVar12;
  longlong lVar13;
  undefined8 uVar14;
  undefined8 uVar15;
  undefined8 uVar16;
  undefined8 uVar17;
  undefined8 uVar18;
  undefined8 uVar19;
  undefined8 uVar20;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar21;
  undefined8 *******pppppppuVar22;
  size_t sVar23;
  longlong lVar24;
  float fVar25;
  undefined1 auStack_478 [32];
  undefined8 local_458;
  undefined8 local_450;
  undefined8 local_448;
  undefined1 local_440;
  undefined8 local_438;
  undefined8 local_430;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_428;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_420;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_418;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_410;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_408;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_400;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_3f8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_3f0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_3e8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_3e0 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_3c0 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_3a0 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_380 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_360 [32];
  undefined8 local_340;
  undefined1 local_338 [72];
  undefined1 local_2f0 [72];
  undefined8 local_2a8 [2];
  longlong local_298;
  ulonglong local_290;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_288;
  undefined7 uStack_287;
  undefined8 local_278;
  ulonglong local_270;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_268;
  undefined7 uStack_267;
  undefined8 local_258;
  ulonglong local_250;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_248 [32];
  undefined8 ******local_228 [2];
  undefined8 local_218;
  ulonglong local_210;
  undefined8 ******local_208 [2];
  undefined8 local_1f8;
  ulonglong local_1f0;
  undefined1 local_1e8 [432];
  ulonglong local_38;
  local_340 = 0xfffffffffffffffe;
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_478;
  lVar13 = 0;
  local_420 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              ((ulonglong)local_420 & 0xffffffff00000000);
  piVar12 = (int *)(param_1 + 0x48);
  if (*piVar12 == 0) {
    *piVar12 = 6;
    *(undefined8 *)(param_1 + 0x50) = 0;
    if (*(longlong *)(param_1 + 0x88) != 0) {
      FUN_14000b018(*(longlong *)(param_1 + 0x88),piVar12);
    }
  }
  pbVar21 = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)(param_1 + 0x50);
  if (DAT_14040b600 < 14.944) {
    DAT_14040b5fc = DAT_14040b5fc - DAT_14040b5f8;
  }
  local_250 = 0xf;
  local_258 = 0;
  local_268 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  local_428 = pbVar21;
  FUN_140004e60(&local_268,"OptionsMenu",0xb);
  uVar6 = FUN_140008a50();
  lVar7 = FUN_14001dc6c(uVar6,&local_268);
  if (0xf < local_250) {
    FUN_140004184(CONCAT71(uStack_267,local_268),local_250 + 1,1);
  }
  local_250 = 0xf;
  local_258 = 0;
  local_268 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  puVar8 = (undefined8 *)FUN_140098634(piVar12,local_2a8);
  puVar9 = (undefined8 *)FUN_140020554(pbVar21,&local_288);
  if (0xf < (ulonglong)puVar8[3]) {
    puVar8 = (undefined8 *)*puVar8;
  }
  if (0xf < (ulonglong)puVar9[3]) {
    puVar9 = (undefined8 *)*puVar9;
  }
  FUN_1400999a8("Clicked %s entity at %s",puVar9,puVar8);
  if (0xf < local_270) {
    FUN_140004184(CONCAT71(uStack_287,local_288),local_270 + 1,1);
  }
  local_270 = 0xf;
  local_278 = 0;
  local_288 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  if (0xf < local_290) {
    FUN_140004184(local_2a8[0],local_290 + 1,1);
  }
  puVar8 = (undefined8 *)FUN_140020554(pbVar21,local_2a8);
  puVar1 = puVar8 + 2;
  if (0xf < (ulonglong)puVar8[3]) {
    puVar8 = (undefined8 *)*puVar8;
  }
  sVar23 = 7;
  if (*puVar1 < 7) {
    sVar23 = *puVar1;
  }
  if ((sVar23 == 0) || (uVar4 = memcmp(puVar8,"music_0",sVar23), uVar4 == 0)) {
    if (*puVar1 < 7) {
      uVar4 = 0xffffffff;
    }
    else {
      uVar4 = (uint)(7 < *puVar1);
    }
  }
  if (0xf < local_290) {
    FUN_140004184(local_2a8[0],local_290 + 1,1);
  }
  if (uVar4 == 0) {
    local_250 = 0xf;
    local_258 = 0;
    local_268 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_268,"musicDisabled",0xd);
    uVar6 = FUN_1400a6e18();
    puVar10 = (undefined4 *)FUN_1400a4594(uVar6,&local_268);
    *puVar10 = 5;
    puVar10[4] = 1;
    if (*(longlong *)(puVar10 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(puVar10 + 0x10),puVar10);
    }
    if (0xf < local_250) {
      FUN_140004184(CONCAT71(uStack_267,local_268),local_250 + 1,1);
    }
    plVar11 = (longlong *)FUN_1400a20b8();
    (**(code **)(*plVar11 + 0x38))(plVar11,0);
    DAT_14040b5fc = DAT_14040b5fc + 1;
    return;
  }
  puVar8 = (undefined8 *)FUN_140020554(pbVar21,local_2a8);
  puVar1 = puVar8 + 2;
  if (0xf < (ulonglong)puVar8[3]) {
    puVar8 = (undefined8 *)*puVar8;
  }
  sVar23 = 7;
  if (*puVar1 < 7) {
    sVar23 = *puVar1;
  }
  if ((sVar23 == 0) || (uVar4 = memcmp(puVar8,"music_1",sVar23), uVar4 == 0)) {
    if (*puVar1 < 7) {
      uVar4 = 0xffffffff;
    }
    else {
      uVar4 = (uint)(7 < *puVar1);
    }
  }
  if (0xf < local_290) {
    FUN_140004184(local_2a8[0],local_290 + 1);
  }
  if (uVar4 == 0) {
    local_250 = 0xf;
    local_258 = 0;
    local_268 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_268,"musicDisabled",0xd);
    uVar6 = FUN_1400a6e18();
    puVar10 = (undefined4 *)FUN_1400a4594(uVar6,&local_268);
    *puVar10 = 5;
    puVar10[4] = 0;
    if (*(longlong *)(puVar10 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(puVar10 + 0x10),puVar10);
    }
    if (0xf < local_250) {
      FUN_140004184(CONCAT71(uStack_267,local_268),local_250 + 1,1);
    }
    DAT_14040b5fc = DAT_14040b5fc - ((int)DAT_14040b5f8 + (int)DAT_14040b600);
    plVar11 = (longlong *)FUN_1400a20b8();
    (**(code **)(*plVar11 + 0x38))(plVar11,1);
    fVar25 = 149.501;
LAB_14021227c:
    if (fVar25 <= DAT_14040b600) {
      return;
    }
    DAT_14040b5fc = DAT_14040b5fc - DAT_14040b5f8;
    return;
  }
  uVar6 = FUN_140020554(pbVar21,local_2a8);
  cVar3 = FUN_1401b4fbc(uVar6,"check_keyboard");
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
  if (cVar3 == '\0') {
    uVar6 = FUN_140020554(pbVar21,local_2a8);
    cVar3 = FUN_1401b4fbc(uVar6,"Parental");
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
    if (cVar3 == '\0') {
      uVar6 = FUN_140020554(pbVar21,local_2a8);
      cVar3 = FUN_1401b4fbc(uVar6,"check_swear");
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
      if (cVar3 != '\0') {
        DAT_14040b5fc = DAT_14040b5fc - ((int)DAT_14040b5f8 + (int)DAT_14040b600);
        local_270 = 0xf;
        local_278 = 0;
        local_288 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004e60(&local_288,"checked");
        piVar12 = (int *)FUN_14006a64c(pbVar21 + 0x88);
        if (*piVar12 == 0) {
          *piVar12 = 5;
          piVar12[4] = 0;
          if (*(longlong *)(piVar12 + 0x10) != 0) {
            FUN_14000b018();
          }
        }
        iVar2 = piVar12[4];
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_288);
        local_278 = 0;
        local_270 = 0;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                  (&local_288,false,0);
        FUN_140004e60(&local_288,"swearFilter",0xb);
        uVar6 = FUN_1400a6e18();
        puVar10 = (undefined4 *)FUN_1400a4594(uVar6,&local_288);
        *puVar10 = 5;
        puVar10[4] = (uint)(iVar2 != 0);
        if (*(longlong *)(puVar10 + 0x10) != 0) {
          FUN_14000b018(*(longlong *)(puVar10 + 0x10),puVar10);
        }
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_288);
        lVar13 = FUN_1400a6e18();
        if (*(char *)(*(longlong *)(lVar13 + 0x1010) + 0x125) == '\0') {
          return;
        }
        uVar6 = FUN_1400a6e70();
        FUN_1401aaee4(uVar6);
        return;
      }
      uVar6 = FUN_140020554(pbVar21,local_2a8);
      cVar3 = FUN_1401b4fbc(uVar6);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
      if (cVar3 != '\0') {
        local_278 = 0;
        local_270 = 0;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                  (&local_288,false,0);
        FUN_140004e60(&local_288,"checked");
        piVar12 = (int *)FUN_14006a64c(pbVar21 + 0x88);
        if (*piVar12 == 0) {
          *piVar12 = 5;
          piVar12[4] = 0;
          if (*(longlong *)(piVar12 + 0x10) != 0) {
            FUN_14000b018();
          }
        }
        iVar2 = piVar12[4];
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_288);
        DAT_14040b5fc = DAT_14040b5fc + 0x57;
        local_278 = 0;
        local_270 = 0;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                  (&local_288,false,0);
        FUN_140004e60(&local_288,"touch");
        uVar6 = FUN_1400a6e18();
        puVar10 = (undefined4 *)FUN_1400a4594(uVar6);
        *puVar10 = 5;
        puVar10[4] = (uint)(iVar2 != 0);
        if (*(longlong *)(puVar10 + 0x10) != 0) {
          FUN_14000b018();
        }
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_288);
        FUN_1400999a8("Toggling touch");
        local_278 = 0;
        local_270 = 0;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                  (&local_288,false,0);
        FUN_140004e60(&local_288,"OnDelete",8);
        uVar5 = FUN_1400068b8();
        uVar6 = FUN_1400a2098();
        local_450 = CONCAT44(local_450._4_4_,uVar5);
        local_458 = 0;
        FUN_14006791c(uVar6,lVar7,0,&local_288);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_288);
        DAT_14040b5fc = DAT_14040b5fc + 0x2b;
        local_428 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_338;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8,
                   "FromMainMenu");
        uVar6 = FUN_140019858(local_338,1);
        piVar12 = (int *)FUN_14006a64c(lVar7 + 0x88,local_2a8);
        if (*piVar12 == 0) {
          *piVar12 = 5;
          piVar12[4] = 0;
          if (*(longlong *)(piVar12 + 0x10) != 0) {
            FUN_14000b018(*(longlong *)(piVar12 + 0x10),piVar12);
          }
        }
        uVar14 = FUN_140019858(local_2f0,piVar12[4]);
        FUN_140031648(local_1e8,uVar14,uVar6);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
        DAT_14040b5f9 = 1;
        uVar5 = FUN_1400068b8();
        uVar6 = FUN_1400a2098();
        local_458 = CONCAT44(local_458._4_4_,uVar5);
        FUN_140067d5c(uVar6,FUN_14021025c,200,local_1e8);
        _eh_vector_destructor_iterator_(local_1e8,0x48,6,FUN_1400983f0);
        return;
      }
      uVar6 = FUN_140020554(pbVar21,local_2a8);
      cVar3 = FUN_1401b4fbc(uVar6,"check_enter");
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
      if (cVar3 != '\0') {
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8,
                   "checked");
        piVar12 = (int *)FUN_14006a64c(pbVar21 + 0x88,local_2a8);
        if (*piVar12 == 0) {
          *piVar12 = 5;
          piVar12[4] = 0;
          if (*(longlong *)(piVar12 + 0x10) != 0) {
            FUN_14000b018(*(longlong *)(piVar12 + 0x10),piVar12);
          }
        }
        iVar2 = piVar12[4];
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8,
                   "enter");
        uVar6 = FUN_1400a6e18();
        puVar10 = (undefined4 *)FUN_1400a4594(uVar6,local_2a8);
        *puVar10 = 5;
        puVar10[4] = (uint)(iVar2 != 0);
        if (*(longlong *)(puVar10 + 0x10) != 0) {
          FUN_14000b018(*(longlong *)(puVar10 + 0x10),puVar10);
        }
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
        FUN_1400999a8("Toggling enter");
        return;
      }
      uVar6 = FUN_140020554(pbVar21,local_2a8);
      cVar3 = FUN_1401b4fbc(uVar6,"check_addJump");
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
      if (cVar3 != '\0') {
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8,
                   "checked");
        piVar12 = (int *)FUN_14006a64c(pbVar21 + 0x88,local_2a8);
        if (*piVar12 == 0) {
          *piVar12 = 5;
          piVar12[4] = 0;
          if (*(longlong *)(piVar12 + 0x10) != 0) {
            FUN_14000b018(*(longlong *)(piVar12 + 0x10),piVar12);
          }
        }
        iVar2 = piVar12[4];
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
        DAT_14040b600 = DAT_14040b600 + 43409.2;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8,
                   "addJump");
        uVar6 = FUN_1400a6e18();
        puVar10 = (undefined4 *)FUN_1400a4594(uVar6,local_2a8);
        *puVar10 = 5;
        puVar10[4] = (uint)(iVar2 != 0);
        if (*(longlong *)(puVar10 + 0x10) != 0) {
          FUN_14000b018(*(longlong *)(puVar10 + 0x10),puVar10);
        }
LAB_140212a90:
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
        FUN_1401fc91c();
        return;
      }
      uVar6 = FUN_140020554(pbVar21,local_2a8);
      cVar3 = FUN_1401b4fbc(uVar6,"check_rememberZoom");
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
      if (cVar3 != '\0') {
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8,
                   "checked");
        piVar12 = (int *)FUN_14006a64c(pbVar21 + 0x88,local_2a8);
        if (*piVar12 == 0) {
          *piVar12 = 5;
          piVar12[4] = 0;
          if (*(longlong *)(piVar12 + 0x10) != 0) {
            FUN_14000b018(*(longlong *)(piVar12 + 0x10),piVar12);
          }
        }
        iVar2 = piVar12[4];
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8,
                   "rememberZoom");
        uVar6 = FUN_1400a6e18();
        puVar10 = (undefined4 *)FUN_1400a4594(uVar6,local_2a8);
        *puVar10 = 5;
        puVar10[4] = (uint)(iVar2 != 0);
        if (*(longlong *)(puVar10 + 0x10) != 0) {
          FUN_14000b018(*(longlong *)(puVar10 + 0x10),puVar10);
        }
        goto LAB_140212a90;
      }
      uVar6 = FUN_140020554(pbVar21,local_2a8);
      cVar3 = FUN_1401b4fbc(uVar6,"check_fullscreen");
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
      if (cVar3 != '\0') {
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8,
                   "checked");
        piVar12 = (int *)FUN_14006a64c(pbVar21 + 0x88,local_2a8);
        if (*piVar12 == 0) {
          *piVar12 = 5;
          piVar12[4] = 0;
          if (*(longlong *)(piVar12 + 0x10) != 0) {
            FUN_14000b018(*(longlong *)(piVar12 + 0x10),piVar12);
          }
        }
        iVar2 = piVar12[4];
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
        plVar11 = (longlong *)FUN_1400a6e18();
        (**(code **)(*plVar11 + 0x80))(plVar11,iVar2 != 0);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8,
                   "OnDelete");
        uVar5 = FUN_1400068b8();
        uVar6 = FUN_1400a2098();
        local_450 = CONCAT44(local_450._4_4_,uVar5);
        local_458 = 0;
        FUN_14006791c(uVar6,lVar7,0,local_2a8);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
        local_428 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2f0;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8,
                   "FromMainMenu");
        uVar6 = FUN_140019858(local_2f0,1);
        piVar12 = (int *)FUN_14006a64c(lVar7 + 0x88,local_2a8);
        if (*piVar12 == 0) {
          *piVar12 = 5;
          piVar12[4] = 0;
          if (*(longlong *)(piVar12 + 0x10) != 0) {
            FUN_14000b018(*(longlong *)(piVar12 + 0x10),piVar12);
          }
        }
        uVar14 = FUN_140019858(local_338,piVar12[4]);
        FUN_140031648(local_1e8,uVar14,uVar6);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
        DAT_14040b5fc = DAT_14040b5fc + 1;
        uVar5 = FUN_1400068b8();
        uVar6 = FUN_1400a2098();
        local_458 = CONCAT44(local_458._4_4_,uVar5);
        FUN_140067d5c(uVar6,FUN_14021025c,200,local_1e8);
        _eh_vector_destructor_iterator_(local_1e8,0x48,6,FUN_1400983f0);
        return;
      }
      uVar6 = FUN_140020554(pbVar21,local_2a8);
      cVar3 = FUN_1401b4fbc(uVar6,"check_use_spacebar_for_punch");
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
      if (cVar3 != '\0') {
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8,
                   "checked");
        piVar12 = (int *)FUN_14006a64c(pbVar21 + 0x88,local_2a8);
        if (*piVar12 == 0) {
          *piVar12 = 5;
          piVar12[4] = 0;
          if (*(longlong *)(piVar12 + 0x10) != 0) {
            FUN_14000b018(*(longlong *)(piVar12 + 0x10),piVar12);
          }
        }
        iVar2 = piVar12[4];
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
        DAT_14040b600 = DAT_14040b600 + 6.0;
        plVar11 = (longlong *)FUN_1400a6e18();
        (**(code **)(*plVar11 + 0x90))(plVar11,iVar2 != 0);
        return;
      }
      uVar6 = FUN_140020554(pbVar21,local_2a8);
      cVar3 = FUN_1401b4fbc(uVar6,"sbeat_ad");
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8);
      if (cVar3 == '\0') {
        uVar6 = FUN_140020554(pbVar21,local_248);
        cVar3 = FUN_1401b4fbc(uVar6,&DAT_140359da4);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_248);
        if (cVar3 != '\0') {
          local_3f0 = local_248;
          local_3f8 = local_360;
          local_400 = local_380;
          local_408 = local_3a0;
          local_410 = local_3c0;
          local_418 = local_3e0;
          local_420 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8;
          uVar6 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_248,"");
          uVar14 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                   basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_360,"");
          uVar15 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                   basic_string<char,std::char_traits<char>,std::allocator<char>_>
                             (local_380,"`wLaunch");
          uVar16 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                   basic_string<char,std::char_traits<char>,std::allocator<char>_>
                             (local_3a0,"LaunchCSTSPage");
          uVar17 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                   basic_string<char,std::char_traits<char>,std::allocator<char>_>
                             (local_3c0,"`wCancel");
          uVar18 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                   basic_string<char,std::char_traits<char>,std::allocator<char>_>
                             (local_3e0,"cancel");
          uVar19 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                   basic_string<char,std::char_traits<char>,std::allocator<char>_>
                             ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                              local_2a8,"");
          uVar20 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                   basic_string<char,std::char_traits<char>,std::allocator<char>_>
                             (&local_288,"Launch Customer Support FAQ?");
          local_440 = 1;
          local_458 = uVar17;
          local_450 = uVar16;
          local_448 = uVar15;
          local_438 = uVar14;
          local_430 = uVar6;
          FUN_14021fd64(*(undefined8 *)
                         (*(longlong *)(*(longlong *)(local_428 + 0x118) + 0x118) + 0x118),uVar20,
                        uVar19,uVar18);
          fVar25 = 11.6038;
          goto LAB_14021227c;
        }
        uVar6 = FUN_140020554(pbVar21,local_248);
        cVar3 = FUN_1401b4fbc(uVar6,"support");
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_248);
        if (cVar3 == '\0') {
          uVar6 = FUN_140020554(pbVar21,local_248);
          cVar3 = FUN_1401b4fbc(uVar6,"terms");
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_248);
          if (cVar3 == '\0') {
            uVar6 = FUN_140020554(pbVar21,local_248);
            cVar3 = FUN_1401b4fbc(uVar6,"privacy");
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_248);
            if (cVar3 == '\0') {
              uVar6 = FUN_140020554(pbVar21,local_248);
              cVar3 = FUN_1401b4fbc(uVar6,"privacysettings");
              std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
              ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_248);
              if (cVar3 != '\0') {
                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                basic_string<char,std::char_traits<char>,std::allocator<char>_>
                          ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                           local_2a8,"pop_up_darken");
                uVar6 = FUN_140008a50();
                lVar13 = FUN_14001dc6c(uVar6,local_2a8);
                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                          ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                           local_2a8);
                if (lVar13 != 0) {
                  return;
                }
                FUN_1400239c8(*(undefined8 *)
                               (*(longlong *)(*(longlong *)(pbVar21 + 0x118) + 0x118) + 0x118),1);
                FUN_140024664(*(undefined8 *)
                               (*(longlong *)(*(longlong *)(pbVar21 + 0x118) + 0x118) + 0x118),0,500
                              ,0);
                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                basic_string<char,std::char_traits<char>,std::allocator<char>_>
                          ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                           local_2a8,"OnDelete");
                uVar6 = *(undefined8 *)
                         (*(longlong *)(*(longlong *)(pbVar21 + 0x118) + 0x118) + 0x118);
                uVar5 = FUN_1400068b8();
                uVar14 = FUN_1400a2098();
                local_450 = CONCAT44(local_450._4_4_,uVar5);
                local_458 = 0;
                FUN_14006791c(uVar14,uVar6,500,local_2a8);
                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                          ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                           local_2a8);
                FUN_140205f9c(*(undefined8 *)
                               (*(longlong *)
                                 (*(longlong *)(*(longlong *)(pbVar21 + 0x118) + 0x118) + 0x118) +
                               0x118),1);
                return;
              }
              uVar6 = FUN_140020554(pbVar21,local_248);
              cVar3 = FUN_1401b4fbc(uVar6,&DAT_140359fbc);
              std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
              ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_248);
              if (cVar3 == '\0') {
                uVar6 = FUN_140020554(pbVar21,local_248);
                cVar3 = FUN_1401b4fbc(uVar6,"ResolutionSettings");
                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_248);
                if (cVar3 == '\0') {
                  uVar6 = FUN_140020554(pbVar21,local_248);
                  cVar3 = FUN_1401b4fbc(uVar6,&DAT_14035a054);
                  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_248);
                  if (cVar3 != '\0') {
                    DAT_14040b600 = DAT_14040b600 + 1.0;
                    FUN_140024664(*(undefined8 *)(pbVar21 + 0x118),0,500,0);
                    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                               local_2a8,"OnDelete");
                    uVar6 = *(undefined8 *)(pbVar21 + 0x118);
                    uVar5 = FUN_1400068b8();
                    uVar14 = FUN_1400a2098();
                    local_450 = CONCAT44(local_450._4_4_,uVar5);
                    local_458 = 0;
                    FUN_14006791c(uVar14,uVar6,500,local_2a8);
                    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                               local_2a8);
                    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                    basic_string<char,std::char_traits<char>,std::allocator<char>_>
                              (&local_288,"FromMainMenu");
                    lVar7 = lVar7 + 0x88;
                    piVar12 = (int *)FUN_14006a64c(lVar7,&local_288);
                    if (*piVar12 == 0) {
                      *piVar12 = 5;
                      piVar12[4] = 0;
                      if (*(longlong *)(piVar12 + 0x10) != 0) {
                        FUN_14000b018(*(longlong *)(piVar12 + 0x10),piVar12);
                      }
                    }
                    iVar2 = piVar12[4];
                    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_288);
                    if (iVar2 == 0) {
                      DAT_14040b5fc = DAT_14040b5fc - ((int)DAT_14040b5f8 + (int)DAT_14040b600);
                      FUN_1401feeec(0);
                      DAT_14040b600 = DAT_14040b600 + 214581.0;
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 local_2a8,"changedSkin");
                      piVar12 = (int *)FUN_14006a64c(lVar7,local_2a8);
                      if (*piVar12 == 0) {
                        *piVar12 = 5;
                        piVar12[4] = 0;
                        if (*(longlong *)(piVar12 + 0x10) != 0) {
                          FUN_14000b018(*(longlong *)(piVar12 + 0x10),piVar12);
                        }
                      }
                      iVar2 = piVar12[4];
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 local_2a8);
                      if (iVar2 != 0) {
                        uVar6 = FUN_1400a6e70();
                        FUN_1401aa0b8(uVar6);
                      }
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 local_2a8,"RoleSkinUpdated");
                      piVar12 = (int *)FUN_14006a64c(lVar7,local_2a8);
                      if (*piVar12 == 0) {
                        *piVar12 = 5;
                        piVar12[4] = 0;
                        if (*(longlong *)(piVar12 + 0x10) != 0) {
                          FUN_14000b018(*(longlong *)(piVar12 + 0x10),piVar12);
                        }
                      }
                      iVar2 = piVar12[4];
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 local_2a8);
                      if (iVar2 != 0) {
                        uVar6 = FUN_1400a6e70();
                        FUN_1401aa268(uVar6);
                      }
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 local_2a8,"RoleIconUpdated");
                      piVar12 = (int *)FUN_14006a64c(lVar7,local_2a8);
                      if (*piVar12 == 0) {
                        *piVar12 = 5;
                        piVar12[4] = 0;
                        if (*(longlong *)(piVar12 + 0x10) != 0) {
                          FUN_14000b018(*(longlong *)(piVar12 + 0x10),piVar12);
                        }
                      }
                      iVar2 = piVar12[4];
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 local_2a8);
                      if (iVar2 != 0) {
                        uVar6 = FUN_1400a6e70();
                        FUN_1401aa400(uVar6);
                        DAT_14040b5fc = DAT_14040b5fc + 1;
                      }
                    }
                    else {
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 local_2a8,"changedSkin");
                      piVar12 = (int *)FUN_14006a64c(lVar7,local_2a8);
                      if (*piVar12 == 0) {
                        *piVar12 = 5;
                        piVar12[4] = 0;
                        if (*(longlong *)(piVar12 + 0x10) != 0) {
                          FUN_14000b018(*(longlong *)(piVar12 + 0x10),piVar12);
                        }
                      }
                      iVar2 = piVar12[4];
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 local_2a8);
                      if (iVar2 != 0) {
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    *)local_2a8,"sendSkinColor");
                        uVar6 = FUN_1400a6e18();
                        puVar10 = (undefined4 *)FUN_1400a4594(uVar6,local_2a8);
                        *puVar10 = 5;
                        puVar10[4] = 1;
                        if (*(longlong *)(puVar10 + 0x10) != 0) {
                          FUN_14000b018(*(longlong *)(puVar10 + 0x10),puVar10);
                        }
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    *)local_2a8);
                      }
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 local_2a8,"RoleSkinUpdated");
                      piVar12 = (int *)FUN_14006a64c(lVar7,local_2a8);
                      if (*piVar12 == 0) {
                        *piVar12 = 5;
                        piVar12[4] = 0;
                        if (*(longlong *)(piVar12 + 0x10) != 0) {
                          FUN_14000b018(*(longlong *)(piVar12 + 0x10),piVar12);
                        }
                      }
                      iVar2 = piVar12[4];
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 local_2a8);
                      if (iVar2 != 0) {
                        DAT_14040b600 = DAT_14040b600 + 7805.29;
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    *)local_2a8,"sendRoleSkin");
                        uVar6 = FUN_1400a6e18();
                        puVar10 = (undefined4 *)FUN_1400a4594(uVar6,local_2a8);
                        *puVar10 = 5;
                        puVar10[4] = 1;
                        if (*(longlong *)(puVar10 + 0x10) != 0) {
                          FUN_14000b018(*(longlong *)(puVar10 + 0x10),puVar10);
                        }
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    *)local_2a8);
                      }
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 local_2a8,"RoleIconUpdated");
                      piVar12 = (int *)FUN_14006a64c(lVar7,local_2a8);
                      if (*piVar12 == 0) {
                        *piVar12 = 5;
                        piVar12[4] = 0;
                        if (*(longlong *)(piVar12 + 0x10) != 0) {
                          FUN_14000b018(*(longlong *)(piVar12 + 0x10),piVar12);
                        }
                      }
                      iVar2 = piVar12[4];
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 local_2a8);
                      if (iVar2 != 0) {
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    *)local_2a8,"sendRoleIcon");
                        uVar6 = FUN_1400a6e18();
                        puVar10 = (undefined4 *)FUN_1400a4594(uVar6,local_2a8);
                        *puVar10 = 5;
                        puVar10[4] = 1;
                        if (*(longlong *)(puVar10 + 0x10) != 0) {
                          FUN_14000b018(*(longlong *)(puVar10 + 0x10),puVar10);
                        }
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    *)local_2a8);
                      }
                      FUN_1402074d0(*(undefined8 *)(*(longlong *)(pbVar21 + 0x118) + 0x118));
                    }
                    uVar6 = FUN_1400a6e18();
                    FUN_1400a44fc(uVar6);
                    DAT_14040b5fc = DAT_14040b5fc - ((int)DAT_14040b5f8 + (int)DAT_14040b600);
                    return;
                  }
                  uVar6 = FUN_140020554(pbVar21,local_248);
                  cVar3 = FUN_1401b4fbc(uVar6);
                  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_248);
                  if (cVar3 != '\0') {
                    lVar13 = FUN_1400a2050();
                    cVar3 = *(char *)(lVar13 + 0x2d9);
                    lVar13 = FUN_1400a2050();
                    *(bool *)(lVar13 + 0x2d9) = cVar3 == '\0';
                    return;
                  }
                  local_1f8 = 0;
                  local_1f0 = 0;
                  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                             local_208,false,0);
                  FUN_14028bcd0(local_208);
                  local_218 = 0;
                  local_210 = 0;
                  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                             local_228,false,0);
                  FUN_14028bd90(local_228);
                  DAT_14040b5fc = DAT_14040b5fc + 1;
                  uVar6 = FUN_140020554(pbVar21,local_248);
                  pppppppuVar22 = local_208;
                  if (0xf < local_1f0) {
                    pppppppuVar22 = (undefined8 *******)local_208[0];
                  }
                  lVar13 = FUN_14001a980(uVar6,pppppppuVar22,0,local_1f8);
                  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_248);
                  if (lVar13 == -1) {
                    uVar6 = FUN_140020554(pbVar21,local_248);
                    pppppppuVar22 = local_228;
                    if (0xf < local_210) {
                      pppppppuVar22 = (undefined8 *******)local_228[0];
                    }
                    lVar13 = FUN_14001a980(uVar6,pppppppuVar22,0,local_218);
                    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_248);
                    if (lVar13 == -1) {
                      FUN_14021158c(pbVar21,lVar7);
                    }
                    else {
                      if (DAT_14040b600 < 194.382) {
                        DAT_14040b5fc = DAT_14040b5fc - DAT_14040b5f8;
                      }
                      FUN_140211bc8(pbVar21,lVar7);
                      DAT_14040b5fc = DAT_14040b5fc + 0x59;
                    }
                  }
                  else {
                    FUN_1402118a4(pbVar21,lVar7);
                  }
                  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                             local_228);
                  pbVar21 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                            local_208;
                  goto LAB_1402140d2;
                }
                DAT_14040b600 = DAT_14040b600 + 7.0;
                FUN_1400239c8(lVar7,1);
                DAT_14040b5fc = DAT_14040b5fc + 1;
                uVar6 = *(undefined8 *)(lVar7 + 0x118);
                pbVar21 = operator_new(0x178);
                lVar24 = lVar13;
                local_3e8 = pbVar21;
                if (pbVar21 !=
                    (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0) {
                  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                             local_2a8,"FromMainMenu");
                  local_420 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                              CONCAT44(local_420._4_4_,1);
                  piVar12 = (int *)FUN_14006a64c(lVar7 + 0x88,local_2a8);
                  if (*piVar12 == 0) {
                    *piVar12 = 5;
                    piVar12[4] = 0;
                    if (*(longlong *)(piVar12 + 0x10) != 0) {
                      FUN_14000b018(*(longlong *)(piVar12 + 0x10),piVar12);
                    }
                  }
                  lVar13 = FUN_140041fe0(pbVar21,piVar12[4] != 0,1);
                  lVar24 = 1;
                }
                FUN_14001daa8(uVar6,lVar13);
                if (lVar24 != 0) {
                  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                             local_2a8);
                }
                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                basic_string<char,std::char_traits<char>,std::allocator<char>_>
                          ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                           local_2a8,"OnDelete");
                uVar5 = FUN_1400068b8();
                uVar6 = FUN_1400a2098();
                local_450 = CONCAT44(local_450._4_4_,uVar5);
                local_458 = 0;
                FUN_14006791c(uVar6,lVar7,500,local_2a8);
              }
              else {
                DAT_14040b5fc = DAT_14040b5fc + 0x5f;
                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                basic_string<char,std::char_traits<char>,std::allocator<char>_>
                          ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                           local_2a8,"https://legal.ubi.com/eula/");
                local_3e8 = local_248;
                local_3f0 = local_360;
                local_3f8 = local_380;
                local_400 = local_3a0;
                local_408 = local_3c0;
                local_410 = local_3e0;
                local_418 = &local_288;
                uVar6 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                  (local_248,"");
                uVar14 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                         basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                   (local_360,"");
                uVar15 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                         basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                   (local_380,"`wLaunch");
                uVar16 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                         basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                   (local_3a0,"url");
                uVar17 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                         basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                   (local_3c0,"`wCancel");
                uVar18 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                         basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                   (local_3e0,"cancel");
                local_278 = 0;
                local_270 = 0;
                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                          (&local_288,false,0);
                FUN_140004d38(&local_288,local_2a8,0,0xffffffffffffffff);
                uVar19 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                         basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                   (&local_268,"Visit the EULA page?");
                local_440 = 1;
                local_458 = uVar17;
                local_450 = uVar16;
                local_448 = uVar15;
                local_438 = uVar14;
                local_430 = uVar6;
                FUN_14021fd64(*(undefined8 *)
                               (*(longlong *)(*(longlong *)(pbVar21 + 0x118) + 0x118) + 0x118),
                              uVar19,&local_288,uVar18);
                DAT_14040b5fc = DAT_14040b5fc - ((int)DAT_14040b5f8 + (int)DAT_14040b600);
              }
            }
            else {
              DAT_14040b5fc = DAT_14040b5fc - ((int)DAT_14040b5f8 + (int)DAT_14040b600);
              std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
              basic_string<char,std::char_traits<char>,std::allocator<char>_>
                        ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                         local_2a8,"https://legal.ubi.com/privacypolicy");
              local_3e8 = local_248;
              local_3f0 = local_360;
              local_3f8 = local_380;
              local_400 = local_3a0;
              local_408 = local_3c0;
              local_410 = local_3e0;
              local_418 = &local_288;
              uVar6 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_248,"");
              uVar14 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                       basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_360,"")
              ;
              uVar15 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                       basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                 (local_380,"`wLaunch");
              uVar16 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                       basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                 (local_3a0,"url");
              uVar17 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                       basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                 (local_3c0,"`wCancel");
              uVar18 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                       basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                 (local_3e0,"cancel");
              local_278 = 0;
              local_270 = 0;
              std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                        (&local_288,false,0);
              FUN_140004d38(&local_288,local_2a8,0,0xffffffffffffffff);
              uVar19 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                       basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                 (&local_268,"Visit the Privacy Policy page?");
              local_440 = 1;
              local_458 = uVar17;
              local_450 = uVar16;
              local_448 = uVar15;
              local_438 = uVar14;
              local_430 = uVar6;
              FUN_14021fd64(*(undefined8 *)
                             (*(longlong *)(*(longlong *)(pbVar21 + 0x118) + 0x118) + 0x118),uVar19,
                            &local_288,uVar18);
            }
          }
          else {
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>
                      ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8,
                       "https://legal.ubi.com/termsofuse");
            local_3e8 = local_248;
            local_3f0 = local_360;
            local_3f8 = local_380;
            local_400 = local_3a0;
            local_408 = local_3c0;
            local_410 = local_3e0;
            local_418 = &local_288;
            uVar6 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                    basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_248,"");
            uVar14 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                     basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_360,"");
            uVar15 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                     basic_string<char,std::char_traits<char>,std::allocator<char>_>
                               (local_380,"`wLaunch");
            uVar16 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                     basic_string<char,std::char_traits<char>,std::allocator<char>_>
                               (local_3a0,"url");
            uVar17 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                     basic_string<char,std::char_traits<char>,std::allocator<char>_>
                               (local_3c0,"`wCancel");
            uVar18 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                     basic_string<char,std::char_traits<char>,std::allocator<char>_>
                               (local_3e0,"cancel");
            local_278 = 0;
            local_270 = 0;
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                      (&local_288,false,0);
            FUN_140004d38(&local_288,local_2a8,0,0xffffffffffffffff);
            uVar19 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                     basic_string<char,std::char_traits<char>,std::allocator<char>_>
                               (&local_268,"Visit the Terms of Use page?");
            local_440 = 1;
            local_458 = uVar17;
            local_450 = uVar16;
            local_448 = uVar15;
            local_438 = uVar14;
            local_430 = uVar6;
            FUN_14021fd64(*(undefined8 *)
                           (*(longlong *)(*(longlong *)(pbVar21 + 0x118) + 0x118) + 0x118),uVar19,
                          &local_288,uVar18);
          }
        }
        else {
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8,
                     "https://growtopiagame.com/support.php");
          local_3e8 = local_248;
          local_3f0 = local_360;
          local_3f8 = local_380;
          local_400 = local_3a0;
          local_408 = local_3c0;
          local_410 = local_3e0;
          local_418 = &local_288;
          uVar6 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_248,"");
          uVar14 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                   basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_360,"");
          uVar15 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                   basic_string<char,std::char_traits<char>,std::allocator<char>_>
                             (local_380,"`wLaunch");
          uVar16 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                   basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_3a0,"url");
          uVar17 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                   basic_string<char,std::char_traits<char>,std::allocator<char>_>
                             (local_3c0,"`wCancel");
          uVar18 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                   basic_string<char,std::char_traits<char>,std::allocator<char>_>
                             (local_3e0,"cancel");
          local_278 = 0;
          local_270 = 0;
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                    (&local_288,false,0);
          FUN_140004d38(&local_288,local_2a8,0,0xffffffffffffffff);
          uVar19 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                   basic_string<char,std::char_traits<char>,std::allocator<char>_>
                             (&local_268,"Visit the Support page?");
          local_440 = 1;
          local_458 = uVar17;
          local_450 = uVar16;
          local_448 = uVar15;
          local_438 = uVar14;
          local_430 = uVar6;
          FUN_14021fd64(*(undefined8 *)
                         (*(longlong *)(*(longlong *)(pbVar21 + 0x118) + 0x118) + 0x118),uVar19,
                        &local_288,uVar18);
        }
      }
      else {
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8,
                   "https://www.60beat.com/?Click=326");
        local_428 = &local_268;
        local_420 = local_3e0;
        local_418 = local_3c0;
        local_410 = local_3a0;
        local_408 = local_380;
        local_400 = local_360;
        local_3f8 = &local_288;
        uVar6 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_268,"");
        uVar14 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                 basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_3e0,"");
        uVar15 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                 basic_string<char,std::char_traits<char>,std::allocator<char>_>
                           (local_3c0,"`wLaunch");
        uVar16 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                 basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_3a0,"url");
        uVar17 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                 basic_string<char,std::char_traits<char>,std::allocator<char>_>
                           (local_380,"`wCancel");
        uVar18 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                 basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_360,"cancel")
        ;
        local_278 = 0;
        local_270 = 0;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                  (&local_288,false,0);
        FUN_140004d38(&local_288,local_2a8,0,0xffffffffffffffff);
        uVar19 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                 basic_string<char,std::char_traits<char>,std::allocator<char>_>
                           (local_248,
                            "Would you like to visit 60beat\'s webpage and learn more about their gamepad?"
                           );
        local_440 = 1;
        local_458 = uVar17;
        local_450 = uVar16;
        local_448 = uVar15;
        local_438 = uVar14;
        local_430 = uVar6;
        FUN_14021fd64(*(undefined8 *)(*(longlong *)(*(longlong *)(pbVar21 + 0x118) + 0x118) + 0x118)
                      ,uVar19,&local_288,uVar18);
      }
    }
    else {
      DAT_14040b5fc = DAT_14040b5fc + 7;
      local_428 = &local_288;
      local_270 = 0xf;
      local_278 = 0;
      local_288 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_288,"parentalpass",0xc);
      uVar6 = FUN_1400a6e18();
      FUN_1400a49b4(uVar6,local_2a8,&local_288);
      DAT_14040b600 = DAT_14040b600 + 95751.9;
      FUN_1400239c8(lVar7,1);
      if (local_298 == 0) {
        FUN_1402188cc(lVar7);
      }
      else {
        FUN_14021b360();
      }
    }
    pbVar21 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_2a8;
  }
  else {
    DAT_14040b5fc = DAT_14040b5fc + 0x5e;
    local_270 = 0xf;
    local_278 = 0;
    local_288 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_288,"checked",7);
    piVar12 = (int *)FUN_14006a64c(pbVar21 + 0x88,&local_288);
    if (*piVar12 == 0) {
      *piVar12 = 5;
      piVar12[4] = 0;
      if (*(longlong *)(piVar12 + 0x10) != 0) {
        FUN_14000b018(*(longlong *)(piVar12 + 0x10),piVar12);
      }
    }
    iVar2 = piVar12[4];
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_288);
    local_270 = 0xf;
    local_278 = 0;
    local_288 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_288,"external_keyboard",0x11);
    uVar6 = FUN_1400a6e18();
    puVar10 = (undefined4 *)FUN_1400a4594(uVar6,&local_288);
    *puVar10 = 5;
    puVar10[4] = (uint)(iVar2 != 0);
    if (*(longlong *)(puVar10 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(puVar10 + 0x10),puVar10);
    }
    pbVar21 = &local_288;
  }
LAB_1402140d2:
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(pbVar21);
  return;
}