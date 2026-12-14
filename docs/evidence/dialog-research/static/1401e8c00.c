/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401e8c00(longlong param_1)

{
  int *piVar1;
  ulonglong *puVar2;
  ulonglong uVar3;
  ulonglong uVar4;
  char cVar5;
  char cVar6;
  char cVar7;
  uint uVar8;
  uint uVar9;
  int iVar10;
  undefined8 uVar11;
  longlong lVar12;
  undefined8 *puVar13;
  undefined8 *puVar14;
  longlong lVar15;
  undefined8 uVar16;
  longlong lVar17;
  undefined8 uVar18;
  undefined8 uVar19;
  undefined8 uVar20;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar21;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar22;
  size_t sVar23;
  undefined1 auStack_258 [32];
  undefined8 local_238;
  undefined8 local_230;
  undefined8 local_228;
  undefined1 local_220;
  undefined8 local_218;
  undefined8 local_210;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_208;
  undefined4 local_200;
  undefined4 local_1fc;
  undefined8 local_1f0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_1e8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_1e0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_1d8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_1d0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_1c8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_1c0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_1b8 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_198 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_178 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_158 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_138 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_118 [16];
  undefined8 local_108;
  undefined8 local_100;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_f8;
  undefined7 uStack_f7;
  longlong local_e8;
  ulonglong local_e0;
  undefined8 local_d8 [3];
  ulonglong local_c0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_b8;
  undefined7 uStack_b7;
  ulonglong local_a8;
  ulonglong local_a0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_98 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_78 [16];
  undefined8 local_68;
  undefined8 local_60;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_58 [32];
  ulonglong local_38;
  
  local_1f0 = 0xfffffffffffffffe;
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_258;
  local_e0 = 0xf;
  local_e8 = 0;
  local_f8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_f8,"ConfirmMenu",0xb);
  uVar11 = FUN_140008a50();
  lVar12 = FUN_14001dc6c(uVar11,&local_f8);
  if (0xf < local_e0) {
    FUN_140004184(CONCAT71(uStack_f7,local_f8),local_e0 + 1,1);
  }
  if (lVar12 != 0) {
    return;
  }
  piVar1 = (int *)(param_1 + 0x48);
  if (*piVar1 == 0) {
    *piVar1 = 6;
    *(undefined8 *)(param_1 + 0x50) = 0;
    if (*(longlong *)(param_1 + 0x88) != 0) {
      FUN_14000b018(*(longlong *)(param_1 + 0x88),piVar1);
    }
  }
  lVar12 = *(longlong *)(param_1 + 0x50);
  DAT_14040b498 = DAT_14040b498 + 199969.0;
  puVar13 = (undefined8 *)FUN_140098634(piVar1,local_d8);
  puVar14 = (undefined8 *)FUN_140020554(lVar12,&local_f8);
  if (0xf < (ulonglong)puVar13[3]) {
    puVar13 = (undefined8 *)*puVar13;
  }
  if (0xf < (ulonglong)puVar14[3]) {
    puVar14 = (undefined8 *)*puVar14;
  }
  FUN_1400999a8("Clicked %s entity at %s",puVar14,puVar13);
  if (0xf < local_e0) {
    FUN_140004184(CONCAT71(uStack_f7,local_f8),local_e0 + 1,1);
  }
  local_e0 = 0xf;
  local_e8 = 0;
  local_f8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  if (0xf < local_c0) {
    FUN_140004184(local_d8[0],local_c0 + 1,1);
  }
  DAT_14040b498 = DAT_14040b498 + 0.0;
  puVar13 = (undefined8 *)FUN_140020554(lVar12,local_d8);
  puVar2 = puVar13 + 2;
  if (0xf < (ulonglong)puVar13[3]) {
    puVar13 = (undefined8 *)*puVar13;
  }
  sVar23 = 9;
  if (*puVar2 < 9) {
    sVar23 = *puVar2;
  }
  if ((sVar23 == 0) || (uVar8 = memcmp(puVar13,"button_ok",sVar23), uVar8 == 0)) {
    if (*puVar2 < 9) {
      uVar8 = 0xffffffff;
    }
    else {
      uVar8 = (uint)(9 < *puVar2);
    }
  }
  if (0xf < local_c0) {
    FUN_140004184(local_d8[0],local_c0 + 1);
  }
  if (uVar8 != 0) {
    uVar11 = FUN_140020554(lVar12,local_98);
    cVar5 = FUN_1401b4fbc(uVar11,"button_cancel");
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_98);
    if (cVar5 != '\0') {
      FUN_1400999a8("Canceled");
      lVar12 = *(longlong *)(lVar12 + 0x118);
      local_100 = 0xf;
      local_108 = 0;
      local_118[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(local_118,"returnName",10);
      lVar15 = FUN_14006a64c(lVar12 + 0x88,local_118);
      local_e0 = 0xf;
      local_e8 = 0;
      local_f8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004d38(&local_f8,lVar15 + 0x20,0,0xffffffffffffffff);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_118);
      cVar5 = FUN_1401b4fbc(&local_f8,"give_ring");
      cVar6 = FUN_1401b4fbc(&local_f8,"check_ring");
      cVar7 = FUN_1401b4fbc(&local_f8,"crime_edit");
      if ((((cVar7 != '\0') || (cVar7 = FUN_1401b4fbc(&local_f8,"prezgob"), cVar7 != '\0')) ||
          (cVar7 = FUN_1401b4fbc(&local_f8,"surgery"), cVar7 != '\0')) ||
         ((cVar5 != '\0' || (cVar6 != '\0')))) {
        local_a0 = 0xf;
        local_a8 = 0;
        local_b8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004e60(&local_b8,"buttonClicked|button_cancel\n",0x1c);
        FUN_1401e34a4(lVar12,&local_b8);
        DAT_14040b498 = DAT_14040b498 + 228791.0;
      }
      FUN_1401e2a48(lVar12,1,1);
      if ((cVar5 != '\0') || (cVar6 != '\0')) {
        FUN_1401e82e8(lVar12);
        DAT_14040b494 = DAT_14040b494 + 0x11;
      }
      pbVar22 = &local_f8;
      goto LAB_1401e9062;
    }
    uVar11 = FUN_140020554(lVar12,local_98);
    cVar5 = FUN_1401b4fbc(uVar11);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_98);
    local_108 = 0;
    if (cVar5 != '\0') {
      local_100 = 0xf;
      local_118[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(local_118,"scroll_child",0xc);
      uVar11 = FUN_14001dc6c(*(undefined8 *)(lVar12 + 0x118),local_118);
      FUN_1401e2a48(uVar11,1,1);
      pbVar22 = local_118;
      goto LAB_1401e9062;
    }
    local_208 = local_118;
    local_100 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_118,false,0);
    FUN_140004e60(local_118,"player_picker_");
    uVar11 = FUN_140020554(lVar12,local_98);
    cVar5 = FUN_140093b0c(uVar11,local_118);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_98);
    if (cVar5 == '\0') {
      local_208 = local_98;
      uVar11 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
               basic_string<char,std::char_traits<char>,std::allocator<char>_>
                         (local_98,"confirm_item_picker_");
      uVar16 = FUN_140020554(lVar12,local_d8);
      cVar5 = FUN_140093b0c(uVar16,uVar11);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_d8);
      if (cVar5 == '\0') {
        local_208 = local_98;
        uVar11 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                 basic_string<char,std::char_traits<char>,std::allocator<char>_>
                           (local_98,"simple_item_picker_");
        uVar16 = FUN_140020554(lVar12,local_d8);
        cVar5 = FUN_140093b0c(uVar16,uVar11);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_d8);
        if (cVar5 == '\0') {
          local_208 = local_98;
          uVar11 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                   basic_string<char,std::char_traits<char>,std::allocator<char>_>
                             (local_98,"item_picker_");
          uVar16 = FUN_140020554(lVar12,local_d8);
          cVar5 = FUN_140093b0c(uVar16,uVar11);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_d8);
          if (cVar5 == '\0') {
            local_208 = local_98;
            uVar11 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                     basic_string<char,std::char_traits<char>,std::allocator<char>_>
                               (local_98,"_button_");
            uVar16 = FUN_140020554(lVar12,local_d8);
            cVar5 = FUN_140093b0c(uVar16,uVar11);
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                      ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_d8);
            if (cVar5 == '\0') {
              uVar11 = FUN_140008a50();
              FUN_14001e8e0(uVar11,0);
              return;
            }
            FUN_140020554(lVar12,local_d8);
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_118,"");
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_78,"_button_");
            FUN_140092394(local_78,local_118,local_d8);
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_78);
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_118);
            DAT_14040b494 = DAT_14040b494 + 5;
            puVar13 = (undefined8 *)FUN_14001fda8(local_98,"You clicked button ");
            if (0xf < (ulonglong)puVar13[3]) {
              puVar13 = (undefined8 *)*puVar13;
            }
            FUN_1400999a8(puVar13);
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_98);
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_78,"url");
            lVar15 = FUN_14006a64c(lVar12 + 0x88);
            local_e8 = 0;
            local_e0 = 0;
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                      (&local_f8,false,0);
            FUN_140004d38(&local_f8,lVar15 + 0x20,0,0xffffffffffffffff);
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_78);
            DAT_14040b494 = DAT_14040b494 + 1;
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_98,"urlPrompt");
            lVar15 = FUN_14006a64c(lVar12 + 0x88);
            local_a8 = 0;
            local_a0 = 0;
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                      (&local_b8,false,0);
            FUN_140004d38(&local_b8,lVar15 + 0x20,0,0xffffffffffffffff);
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_98);
            if (local_e8 == 0) {
              uVar11 = FUN_14001fda8(local_58,"buttonClicked|",local_d8);
              uVar11 = FUN_1400313b0(local_1b8,uVar11,&DAT_140353354);
              FUN_1401e34a4(*(undefined8 *)(lVar12 + 0x118),uVar11);
              std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
              ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_58);
              FUN_1401e2a48(*(undefined8 *)(lVar12 + 0x118),0,0);
              FUN_1401e82e8(*(undefined8 *)(lVar12 + 0x118));
            }
            else {
              DAT_14040b494 = DAT_14040b494 + 1;
              cVar5 = FUN_1401b4fbc(&local_f8);
              if (cVar5 == '\0') {
                if (local_a8 == 0) {
                  local_108 = 0;
                  local_100 = 0;
                  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                            (local_118,false,0);
                  FUN_140004d38(local_118,&local_f8,0,0xffffffffffffffff);
                  FUN_14009fff4(local_118);
                  DAT_14040b494 = DAT_14040b494 + 1;
                }
                else {
                  local_208 = local_198;
                  local_1e8 = local_178;
                  local_1d8 = local_138;
                  local_1d0 = local_58;
                  local_1c8 = local_1b8;
                  local_1c0 = local_118;
                  local_1e0 = local_158;
                  uVar11 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                           basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                     (local_198,"");
                  uVar16 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                           basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                     (local_178,"");
                  uVar18 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                           basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                     (local_158,"`wLaunch");
                  uVar19 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                           basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                     (local_138,"url");
                  lVar15 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                           basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                     (local_58,"`wCancel");
                  uVar20 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                           basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                     (local_1b8,"cancel");
                  local_108 = 0;
                  local_100 = 0;
                  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                            (local_118,false,0);
                  FUN_140004d38(local_118,&local_f8,0,0xffffffffffffffff);
                  local_68 = 0;
                  local_60 = 0;
                  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                            (local_78,false,0);
                  FUN_140004d38(local_78,&local_b8,0,0xffffffffffffffff);
                  local_220 = 1;
                  local_238 = lVar15;
                  local_230 = uVar19;
                  local_228 = uVar18;
                  local_218 = uVar16;
                  local_210 = uVar11;
                  FUN_14021fd64(*(undefined8 *)
                                 (*(longlong *)
                                   (*(longlong *)(*(longlong *)(lVar12 + 0x118) + 0x118) + 0x118) +
                                 0x118),local_78,local_118,uVar20);
                  DAT_14040b494 = DAT_14040b494 + 1;
                }
              }
              else {
                FUN_1400999a8("Opening world %s");
                local_108 = 0;
                local_100 = 0;
                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                          (local_118,false,0);
                FUN_140004d38(local_118,&local_b8,0,0xffffffffffffffff);
                FUN_140231974(local_118);
                FUN_1401ce9d0();
                DAT_14040b494 = DAT_14040b494 - ((int)DAT_14040b490 + (int)DAT_14040b498);
                FUN_1401e2a48(*(undefined8 *)(lVar12 + 0x118),0,1);
              }
            }
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_b8);
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_f8);
            goto LAB_1401e93fe;
          }
          DAT_14040b498 = DAT_14040b498 + 194995.0;
          FUN_140020554(lVar12,local_78);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_f8,"");
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_d8,
                     "item_picker_");
          FUN_140092394(local_d8,&local_f8,local_78);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_d8);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_f8);
          puVar13 = (undefined8 *)
                    FUN_14001fda8(local_98,"You clicked item picker, which will be put in var ");
          if (0xf < (ulonglong)puVar13[3]) {
            puVar13 = (undefined8 *)*puVar13;
          }
          FUN_1400999a8(puVar13);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_98);
          lVar15 = *(longlong *)(*(longlong *)(*(longlong *)(lVar12 + 0x118) + 0x118) + 0x118);
          puVar13 = (undefined8 *)FUN_140020554(lVar15,local_98);
          if (0xf < (ulonglong)puVar13[3]) {
            puVar13 = (undefined8 *)*puVar13;
          }
          FUN_1400999a8("BG name is %s",puVar13);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_98);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_d8,
                     "LabelName");
          lVar12 = FUN_14006a64c(lVar12 + 0x88);
          local_108 = 0;
          local_100 = 0;
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                    (local_118,false,0);
          FUN_140004d38(local_118,lVar12 + 0x20,0,0xffffffffffffffff);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_d8);
          if (DAT_14040b498 < 78.9311) {
            DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
          }
          local_200 = FUN_14008fc8c();
          local_1fc = 0;
          local_238 = (ulonglong)local_238._4_4_ << 0x20;
          FUN_140026fcc(lVar15,&local_200,400,1);
          FUN_1400239c8(lVar15,1);
          FUN_140201968(*(undefined8 *)(lVar15 + 0x118),local_78,local_118);
          DAT_14040b494 = DAT_14040b494 + 1;
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_118);
        }
        else {
          FUN_140020554(lVar12,local_78);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_f8,"");
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_d8,
                     "simple_item_picker_");
          FUN_140092394(local_d8,&local_f8,local_78);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_d8);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_f8);
          puVar13 = (undefined8 *)
                    FUN_14001fda8(local_98,"You clicked item picker, which will be put in var ");
          if (0xf < (ulonglong)puVar13[3]) {
            puVar13 = (undefined8 *)*puVar13;
          }
          FUN_1400999a8(puVar13);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_98);
          lVar15 = *(longlong *)(*(longlong *)(*(longlong *)(lVar12 + 0x118) + 0x118) + 0x118);
          puVar13 = (undefined8 *)FUN_140020554(lVar15,local_98);
          if (0xf < (ulonglong)puVar13[3]) {
            puVar13 = (undefined8 *)*puVar13;
          }
          FUN_1400999a8("BG name is %s",puVar13);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_98);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_d8,
                     "LabelName");
          lVar12 = FUN_14006a64c(lVar12 + 0x88);
          local_108 = 0;
          local_100 = 0;
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                    (local_118,false,0);
          FUN_140004d38(local_118,lVar12 + 0x20,0,0xffffffffffffffff);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_d8);
          local_200 = FUN_14008fc8c();
          local_1fc = 0;
          local_238 = (ulonglong)local_238._4_4_ << 0x20;
          FUN_140026fcc(lVar15,&local_200,400,1);
          FUN_1400239c8(lVar15,1);
          FUN_140201968(*(undefined8 *)(lVar15 + 0x118),local_78,local_118);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_118);
        }
      }
      else {
        FUN_140020554(lVar12,local_78);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_b8,"");
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_d8,
                   "confirm_item_picker_");
        FUN_140092394(local_d8,&local_b8,local_78);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_d8);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_b8);
        DAT_14040b494 = DAT_14040b494 + 1;
        puVar13 = (undefined8 *)
                  FUN_14001fda8(local_98,"You clicked item picker, which will be put in var ");
        if (0xf < (ulonglong)puVar13[3]) {
          puVar13 = (undefined8 *)*puVar13;
        }
        FUN_1400999a8(puVar13);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_98);
        lVar15 = *(longlong *)(*(longlong *)(*(longlong *)(lVar12 + 0x118) + 0x118) + 0x118);
        puVar13 = (undefined8 *)FUN_140020554(lVar15,local_98);
        if (0xf < (ulonglong)puVar13[3]) {
          puVar13 = (undefined8 *)*puVar13;
        }
        FUN_1400999a8("BG name is %s",puVar13);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_98);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_d8,
                   "LabelName");
        lVar17 = FUN_14006a64c(lVar12 + 0x88);
        local_e8 = 0;
        local_e0 = 0;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                  (&local_f8,false,0);
        FUN_140004d38(&local_f8,lVar17 + 0x20,0,0xffffffffffffffff);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_d8);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_b8,"ConfirmMsg");
        lVar12 = FUN_14006a64c(lVar12 + 0x88);
        local_108 = 0;
        local_100 = 0;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                  (local_118,false,0);
        FUN_140004d38(local_118,lVar12 + 0x20,0,0xffffffffffffffff);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_b8);
        local_200 = FUN_14008fc8c();
        local_1fc = 0;
        local_238 = (ulonglong)local_238._4_4_ << 0x20;
        FUN_140026fcc(lVar15,&local_200,400,1);
        FUN_1400239c8(lVar15,1);
        FUN_140201994(*(undefined8 *)(lVar15 + 0x118),local_78,&local_f8,local_118);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_118);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_f8);
      }
      pbVar22 = local_78;
    }
    else {
      FUN_140020554(lVar12);
      local_e8 = 0;
      local_e0 = 0;
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_f8,false,0)
      ;
      FUN_140004e60(&local_f8);
      local_108 = 0;
      local_100 = 0;
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_118,false,0)
      ;
      FUN_140004e60(local_118,"player_picker_",0xe);
      FUN_140092394(local_118,&local_f8,local_d8);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_118);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_f8);
      lVar12 = *(longlong *)(*(longlong *)(*(longlong *)(lVar12 + 0x118) + 0x118) + 0x118);
      local_200 = FUN_14008fc8c();
      local_1fc = 0;
      local_238 = (ulonglong)local_238._4_4_ << 0x20;
      FUN_140026fcc(lVar12,&local_200,400,1);
      FUN_1400239c8(lVar12);
      local_108 = 0;
      local_100 = 0;
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_118,false,0)
      ;
      FUN_140004d38(local_118,local_d8,0,0xffffffffffffffff);
      FUN_14021e978(*(undefined8 *)(lVar12 + 0x118),local_118);
LAB_1401e93fe:
      pbVar22 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_d8;
    }
    goto LAB_1401e9062;
  }
  FUN_1400999a8(&DAT_140353154);
  lVar12 = *(longlong *)(lVar12 + 0x118);
  local_e0 = 0xf;
  local_e8 = 0;
  local_f8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_f8,"returnName",10);
  lVar15 = FUN_14006a64c(lVar12 + 0x88,&local_f8);
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004d38(&local_b8,lVar15 + 0x20,0,0xffffffffffffffff);
  if (0xf < local_e0) {
    FUN_140004184(CONCAT71(uStack_f7,local_f8),local_e0 + 1,1);
  }
  uVar4 = local_a0;
  uVar3 = local_a8;
  local_e0 = 0xf;
  local_e8 = 0;
  local_f8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  pbVar22 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
            CONCAT71(uStack_b7,local_b8);
  pbVar21 = &local_b8;
  if (0xf < local_a0) {
    pbVar21 = pbVar22;
  }
  sVar23 = 9;
  if (local_a8 < 9) {
    sVar23 = local_a8;
  }
  if ((sVar23 == 0) || (uVar8 = memcmp(pbVar21,"give_ring",sVar23), uVar8 == 0)) {
    if (uVar3 < 9) {
      uVar8 = 0xffffffff;
    }
    else {
      uVar8 = (uint)(9 < uVar3);
    }
  }
  pbVar21 = &local_b8;
  if (0xf < uVar4) {
    pbVar21 = pbVar22;
  }
  sVar23 = 10;
  if (uVar3 < 10) {
    sVar23 = uVar3;
  }
  if ((sVar23 == 0) || (uVar9 = memcmp(pbVar21,"check_ring",sVar23), uVar9 == 0)) {
    if (uVar3 < 10) {
      uVar9 = 0xffffffff;
    }
    else {
      uVar9 = (uint)(10 < uVar3);
    }
  }
  pbVar21 = &local_b8;
  if (0xf < uVar4) {
    pbVar21 = pbVar22;
  }
  sVar23 = 10;
  if (uVar3 < 10) {
    sVar23 = uVar3;
  }
  if (((sVar23 == 0) || (iVar10 = memcmp(pbVar21,"crime_edit",sVar23), iVar10 == 0)) &&
     (uVar3 == 10)) {
LAB_1401e9011:
    local_100 = 0xf;
    local_108 = 0;
    local_118[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_118,"buttonClicked|button_ok\n",0x18);
    FUN_1401e34a4(lVar12,local_118);
  }
  else {
    pbVar21 = &local_b8;
    if (0xf < uVar4) {
      pbVar21 = pbVar22;
    }
    sVar23 = 7;
    if (uVar3 < 7) {
      sVar23 = uVar3;
    }
    if (((sVar23 == 0) || (iVar10 = memcmp(pbVar21,"prezgob",sVar23), iVar10 == 0)) && (uVar3 == 7))
    goto LAB_1401e9011;
    pbVar21 = &local_b8;
    if (0xf < uVar4) {
      pbVar21 = pbVar22;
    }
    sVar23 = 7;
    if (uVar3 < 7) {
      sVar23 = uVar3;
    }
    if ((((sVar23 == 0) || (iVar10 = memcmp(pbVar21,"surgery",sVar23), iVar10 == 0)) && (uVar3 == 7)
        ) || ((uVar8 == 0 || (uVar9 == 0)))) goto LAB_1401e9011;
  }
  FUN_1401e2a48(lVar12,0,0);
  FUN_1401e82e8(lVar12);
  pbVar22 = &local_b8;
LAB_1401e9062:
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(pbVar22);
  return;
}
