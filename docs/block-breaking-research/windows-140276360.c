/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

longlong FUN_140276360(longlong param_1,longlong *param_2,
                      basic_string<char,std::char_traits<char>,std::allocator<char>_> *param_3)

{
  ushort *puVar1;
  char *pcVar2;
  longlong *plVar3;
  char cVar4;
  ushort uVar5;
  int iVar6;
  uint uVar7;
  uint uVar8;
  int iVar9;
  uint uVar10;
  undefined8 uVar11;
  ulonglong uVar12;
  undefined8 *puVar13;
  longlong lVar14;
  char *pcVar15;
  longlong *plVar16;
  longlong lVar17;
  uint *puVar18;
  size_t _Size;
  char *pcVar19;
  uint *puVar20;
  double dVar21;
  undefined1 auStack_538 [32];
  uint local_518;
  char *local_510;
  char *local_508;
  uint local_4f8;
  uint *local_4f0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_4e8;
  longlong *local_4e0;
  longlong local_4d8;
  longlong *local_4d0;
  undefined8 local_4c0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_4b8;
  char *local_4b0 [2];
  undefined8 local_4a0;
  undefined8 local_498;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_490 [32];
  undefined1 local_470;
  undefined7 uStack_46f;
  undefined8 local_460;
  ulonglong local_458;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_450 [16];
  undefined8 local_440;
  undefined8 local_438;
  undefined1 local_428 [896];
  ulonglong local_a8;
  
  local_4c0 = 0xfffffffffffffffe;
  local_a8 = DAT_1403fff60 ^ (ulonglong)auStack_538;
  plVar16 = (longlong *)(param_1 + 8);
  lVar14 = *(longlong *)(param_1 + 0x10);
  local_4e8 = param_3;
  local_4e0 = plVar16;
  local_4d8 = param_1;
  local_4d0 = param_2;
  local_4b8 = param_3;
  for (lVar17 = *plVar16; lVar17 != lVar14; lVar17 = lVar17 + 0x378) {
    FUN_140282dd4(lVar17);
  }
  *(longlong *)(param_1 + 0x10) = *plVar16;
  lVar14 = *(longlong *)(param_1 + 0x18) - *plVar16;
  lVar14 = SUB168(SEXT816(-0x6c657a3bf6c657a3) * SEXT816(lVar14),8) + lVar14;
  if ((ulonglong)((lVar14 >> 9) - (lVar14 >> 0x3f)) < 0x1194) {
    FUN_1402837b8(plVar16,0x1194);
  }
  FUN_1400999a8("Please wait, loading tile definitions...");
  puVar18 = (uint *)0x0;
  local_4f0 = (uint *)0x0;
  local_438 = 0xf;
  local_440 = 0;
  local_450[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  DAT_14040b9f4 = DAT_14040b9f4 + 0.0;
  if (*local_4d0 == local_4d0[1]) {
    FUN_140006740("Error getting tile definitions");
    if (DAT_14040b9f4 < 76.2042) {
      DAT_14040b9f0 = DAT_14040b9f0 - DAT_14040b9ec;
    }
    uVar12 = *(ulonglong *)(param_3 + 0x18);
    if (0xf < uVar12) {
LAB_1402764c2:
      FUN_140004184(*(undefined8 *)param_3,uVar12 + 1,1);
    }
LAB_1402764cd:
    *(undefined8 *)(param_3 + 0x18) = 0xf;
    *(undefined8 *)(param_3 + 0x10) = 0;
    if (0xf < *(ulonglong *)(param_3 + 0x18)) {
      param_3 = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)param_3;
    }
    *param_3 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
LAB_1402764e5:
    lVar14 = 0;
  }
  else {
    local_4f8 = 0;
    DAT_14040b9f0 = DAT_14040b9f0 + 1;
    local_518 = 0;
    puVar20 = puVar18;
    if (0 < (int)(local_4d0[1] - *local_4d0 >> 5)) {
      do {
        plVar3 = local_4d0;
        lVar14 = 0;
        iVar9 = 1;
        local_458 = 0xf;
        local_460 = 0;
        local_470 = 0;
        FUN_140004e60(&local_470,&DAT_140365e7c,1);
        uVar7 = (uint)puVar20;
        FUN_140096078(plVar3,&local_510,puVar20,&local_470);
        if (0xf < local_458) {
          FUN_140004184(CONCAT71(uStack_46f,local_470),local_458 + 1,1);
        }
        local_458 = 0xf;
        local_460 = 0;
        local_470 = 0;
        if (local_510 != local_508) {
          pcVar15 = local_510;
          if (0xf < *(ulonglong *)(local_510 + 0x18)) {
            pcVar15 = *(char **)local_510;
          }
          if (*pcVar15 == '/') {
            pcVar15 = local_510;
            if (0xf < *(ulonglong *)(local_510 + 0x18)) {
              pcVar15 = *(char **)local_510;
            }
            if (pcVar15[1] == '/') goto LAB_14027853f;
          }
          pcVar15 = local_510;
          if (0xf < *(ulonglong *)(local_510 + 0x18)) {
            pcVar15 = *(char **)local_510;
          }
          if (*pcVar15 != '#') {
            if (uVar7 == ((int)uVar7 / 0x19) * 0x19) {
              if (DAT_14040b9f4 < 85.4719) {
                DAT_14040b9f0 = DAT_14040b9f0 - DAT_14040b9ec;
              }
              OutputDebugStringA(".");
              DAT_14040b9f0 = DAT_14040b9f0 + 0x5f;
              FID_conflict_printf_s(".");
            }
            pcVar15 = local_510;
            pcVar19 = local_510;
            if (0xf < *(ulonglong *)(local_510 + 0x18)) {
              pcVar19 = *(char **)local_510;
            }
            _Size = 8;
            if (*(ulonglong *)(local_510 + 0x10) < 8) {
              _Size = *(size_t *)(local_510 + 0x10);
            }
            if (((_Size == 0) || (iVar6 = memcmp(pcVar19,"add_item",_Size), iVar6 == 0)) &&
               (*(longlong *)(pcVar15 + 0x10) == 8)) {
              DAT_14040b9f4 = DAT_14040b9f4 + 0.0;
              if ((ulonglong)((longlong)local_508 - (longlong)pcVar15 >> 5) < 0x12) {
                FUN_140006740("Malformed tile info on line %d",puVar20);
                FUN_14000bc94(&local_510);
                uVar12 = *(ulonglong *)(local_4e8 + 0x18);
                param_3 = local_4e8;
                if (uVar12 < 0x10) goto LAB_1402764cd;
                goto LAB_1402764c2;
              }
              pcVar19 = pcVar15 + 0x20;
              if (0xf < *(ulonglong *)(pcVar15 + 0x38)) {
                pcVar19 = *(char **)pcVar19;
              }
              uVar7 = FID_conflict_atoi(pcVar19);
              lVar14 = SUB168(SEXT816(-0x6c657a3bf6c657a3) * SEXT816(plVar16[1] - *plVar16),8) +
                       (plVar16[1] - *plVar16);
              local_4f8 = uVar7;
              if ((int)uVar7 < (int)(lVar14 >> 9) - (int)(lVar14 >> 0x3f)) {
                puVar18 = (uint *)((longlong)(int)uVar7 * 0x378 + *plVar16);
                *(undefined2 *)((longlong)puVar18 + 0x72) = 0;
                local_4f0 = puVar18;
              }
              else {
                DAT_14040b9f4 = DAT_14040b9f4 + 5.0;
                uVar11 = FUN_1402829ec(local_428);
                FUN_140284b9c(plVar16,uVar11);
                FUN_140282dd4(local_428);
                lVar14 = SUB168(SEXT816(-0x6c657a3bf6c657a3) * SEXT816(plVar16[1] - *plVar16),8) +
                         (plVar16[1] - *plVar16);
                uVar7 = ((int)(lVar14 >> 9) - (int)(lVar14 >> 0x3f)) - 1;
                puVar18 = (uint *)((longlong)(int)uVar7 * 0x378 + *plVar16);
                pcVar15 = local_510 + 0x20;
                if (0xf < *(ulonglong *)(local_510 + 0x38)) {
                  pcVar15 = *(char **)pcVar15;
                }
                local_4f8 = uVar7;
                local_4f0 = puVar18;
                uVar8 = FID_conflict_atoi(pcVar15);
                if (uVar7 != uVar8) {
                  DAT_14040b9f4 = DAT_14040b9f4 + 4.0;
                  pcVar15 = local_510 + 0x20;
                  if (0xf < *(ulonglong *)(local_510 + 0x38)) {
                    pcVar15 = *(char **)pcVar15;
                  }
                  FUN_140006740("ItemID\'s must be in order! itemID=%d , pieces[1]=%s",uVar7,pcVar15
                               );
                  iVar9 = FUN_1402d3d58();
                  if (iVar9 % 100 == 1) {
                    DAT_14040b9f4 = DAT_14040b9f4 + (float)(int)DAT_14040b9ec;
                  }
LAB_1402785f5:
                  DAT_14040b9f0 = DAT_14040b9f0 - ((int)DAT_14040b9ec + (int)DAT_14040b9f4);
                  FUN_14000bc94(&local_510);
                  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_450);
                  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_4e8);
                  goto LAB_1402764e5;
                }
              }
              FUN_140004e60(puVar18 + 0x44,"No info.",8);
              DAT_14040b9f0 = DAT_14040b9f0 - ((int)DAT_14040b9ec + (int)DAT_14040b9f4);
              *puVar18 = uVar7;
              if (puVar18 + 4 != (uint *)(local_510 + 0x40)) {
                FUN_140004d38(puVar18 + 4,local_510 + 0x40,0,0xffffffffffffffff);
              }
              uVar8 = FUN_14027e060(local_510 + 0x60);
              puVar18[1] = uVar8;
              uVar8 = FUN_14027f39c(local_510 + 0x80);
              puVar18[2] = uVar8;
              uVar8 = FUN_14027fc1c(local_510 + 0xa0);
              puVar18[0x16] = uVar8;
              DAT_14040b9f0 = DAT_14040b9f0 + 0x36;
              uVar8 = FUN_14027f68c(local_510 + 0xc0);
              puVar18[0x19] = uVar8;
              pcVar15 = local_510 + 0xe0;
              if (0xf < *(ulonglong *)(local_510 + 0xf8)) {
                pcVar15 = *(char **)pcVar15;
              }
              iVar9 = FID_conflict_atoi(pcVar15);
              *(char *)(puVar18 + 0x18) = (char)iVar9;
              pcVar15 = local_510 + 0x100;
              if (0xf < *(ulonglong *)(local_510 + 0x118)) {
                pcVar15 = *(char **)pcVar15;
              }
              iVar9 = FID_conflict_atoi(pcVar15);
              *(char *)((longlong)puVar18 + 0x61) = (char)iVar9;
              if (puVar18 + 0xe != (uint *)(local_510 + 0x120)) {
                FUN_140004d38(puVar18 + 0xe,local_510 + 0x120,0,0xffffffffffffffff);
              }
              pcVar15 = local_510 + 0x140;
              if (0xf < *(ulonglong *)(local_510 + 0x158)) {
                pcVar15 = *(char **)pcVar15;
              }
              uVar8 = FID_conflict_atoi(pcVar15);
              puVar18[0xc] = uVar8;
              pcVar15 = local_510 + 0x160;
              if (0xf < *(ulonglong *)(local_510 + 0x178)) {
                pcVar15 = *(char **)pcVar15;
              }
              iVar9 = FID_conflict_atoi(pcVar15);
              *(char *)(puVar18 + 0x1a) = (char)iVar9;
              uVar8 = FUN_140280674(local_510 + 0x180);
              puVar18[0x1b] = uVar8;
              pcVar15 = local_510 + 0x1a0;
              if (0xf < *(ulonglong *)(local_510 + 0x1b8)) {
                pcVar15 = *(char **)pcVar15;
              }
              iVar9 = FID_conflict_atoi(pcVar15);
              *(char *)(puVar18 + 0x1c) = (char)iVar9 * '\x06';
              pcVar15 = local_510 + 0x1c0;
              if (0xf < *(ulonglong *)(local_510 + 0x1d8)) {
                pcVar15 = *(char **)pcVar15;
              }
              uVar8 = FID_conflict_atoi(pcVar15);
              puVar18[0x2e] = uVar8;
              pcVar15 = local_510 + 0x1e0;
              if (0xf < *(ulonglong *)(local_510 + 0x1f8)) {
                pcVar15 = *(char **)pcVar15;
              }
              iVar9 = FID_conflict_atoi(pcVar15);
              *(char *)(puVar18 + 0x36) = (char)iVar9;
              pcVar15 = local_510 + 0x200;
              if (0xf < *(ulonglong *)(local_510 + 0x218)) {
                pcVar15 = *(char **)pcVar15;
              }
              uVar8 = FID_conflict_atoi(pcVar15);
              puVar18[0x4e] = uVar8;
              uVar8 = FUN_14027f4c4(local_510 + 0x220);
              puVar18[3] = uVar8;
              DAT_14040b9f4 = DAT_14040b9f4 + 8.0;
              uVar8 = puVar18[1];
              if (((((uVar8 < 0x35) &&
                    ((0x1008108400160cU >> ((longlong)(int)uVar8 & 0x3fU) & 1) != 0)) ||
                   (uVar8 == 0x65)) || (uVar8 == 0x7a)) &&
                 (cVar4 = FUN_14025c818(uVar7), cVar4 == '\0')) {
                *(ushort *)((longlong)puVar18 + 0x72) = *(ushort *)((longlong)puVar18 + 0x72) | 2;
              }
              if (puVar18[1] == 3) {
                *(ushort *)((longlong)puVar18 + 0x72) =
                     *(ushort *)((longlong)puVar18 + 0x72) | 0x20c;
              }
              FUN_140278f10(local_4d8,uVar7);
              DAT_14040b9f0 = DAT_14040b9f0 + 0x60;
              uVar7 = local_518;
            }
            else {
              cVar4 = FUN_1401b4fbc(pcVar15,"setup_seed");
              if (cVar4 == '\0') {
                cVar4 = FUN_1401b4fbc(pcVar15,"set_cook");
                if (cVar4 == '\0') {
                  cVar4 = FUN_1401b4fbc(pcVar15,"set_lock_power");
                  if (cVar4 == '\0') {
                    cVar4 = FUN_1401b4fbc(pcVar15,&DAT_140365fc8);
                    if (cVar4 == '\0') {
                      cVar4 = FUN_1401b4fbc(pcVar15,"set_minimum_protocol");
                      if (cVar4 == '\0') {
                        cVar4 = FUN_1401b4fbc(pcVar15,"set_flags");
                        if (cVar4 == '\0') {
                          cVar4 = FUN_1401b4fbc(pcVar15,"set_flags2");
                          if (cVar4 == '\0') {
                            cVar4 = FUN_1401b4fbc(pcVar15,"force_rarity");
                            if (cVar4 == '\0') {
                              cVar4 = FUN_1401b4fbc(pcVar15,"set_max_can_hold");
                              if (cVar4 == '\0') {
                                cVar4 = FUN_1401b4fbc(pcVar15,"set_extra_string");
                                if (cVar4 == '\0') {
                                  cVar4 = FUN_1401b4fbc(pcVar15,"pet_name");
                                  if (cVar4 == '\0') {
                                    cVar4 = FUN_1401b4fbc(pcVar15,"null_items");
                                    if (cVar4 == '\0') {
                                      cVar4 = FUN_1401b4fbc(pcVar15,"add_clothes");
                                      if (cVar4 == '\0') {
                                        cVar4 = FUN_1401b4fbc(pcVar15,"quit_processing_items_now");
                                        if (cVar4 != '\0') {
                                          DAT_14040b9f0 = DAT_14040b9f0 + 6;
                                          FUN_1400999a8(
                                                  "Found quit_processing_items_now, quiting item processing earlier, Seth probably wanted to test without local.txt"
                                                  );
LAB_140278758:
                                          FUN_14000bc94(&local_510);
                                          param_3 = local_4e8;
                                          break;
                                        }
                                        cVar4 = FUN_1401b4fbc(pcVar15,"set_client_data");
                                        if (cVar4 == '\0') {
                                          cVar4 = FUN_1401b4fbc(pcVar15,"goodie");
                                          if (cVar4 == '\0') {
                                            cVar4 = FUN_1401b4fbc(pcVar15,"setup_provider");
                                            if (cVar4 == '\0') {
                                              cVar4 = FUN_1401b4fbc(pcVar15,"item_effect");
                                              if ((((cVar4 == '\0') &&
                                                   (cVar4 = FUN_1401b4fbc(pcVar15,"effect_flag"),
                                                   cVar4 == '\0')) &&
                                                  (cVar4 = FUN_1401b4fbc(pcVar15,
                                                  "effect_toggle_flag"), cVar4 == '\0')) &&
                                                 (cVar4 = FUN_1401b4fbc(pcVar15,"effect_toggle_mod")
                                                 , cVar4 == '\0')) {
                                                cVar4 = FUN_1401b4fbc(pcVar15,"effect_flagMay2019");
                                                if (cVar4 == '\0') {
                                                  cVar4 = FUN_1401b4fbc(pcVar15,"set_fx_flags");
                                                  if (cVar4 == '\0') {
                                                    cVar4 = FUN_1401b4fbc(pcVar15,"tile_range");
                                                    if (cVar4 == '\0') {
                                                      cVar4 = FUN_1401b4fbc(pcVar15,"pile_size");
                                                      if (cVar4 == '\0') {
                                                        cVar4 = FUN_1401b4fbc(pcVar15,
                                                  "customized_punch_parameters");
                                                  if (cVar4 == '\0') {
                                                    cVar4 = FUN_1401b4fbc(pcVar15,
                                                  "st_buffstats_percent");
                                                  if (((cVar4 == '\0') &&
                                                      (cVar4 = FUN_1401b4fbc(pcVar15,
                                                  "gross_out_contribute"), cVar4 == '\0')) &&
                                                  (cVar4 = FUN_1401b4fbc(pcVar15,
                                                  "event_buff_percent"), cVar4 == '\0')) {
                                                    puVar13 = (undefined8 *)
                                                              FUN_140095758(local_4d0,local_490,
                                                                            puVar20);
                                                    if (0xf < (ulonglong)puVar13[3]) {
                                                      puVar13 = (undefined8 *)*puVar13;
                                                    }
                                                    FUN_1400999a8(
                                                  "Warning: Unknown line in items data: %s\r\n",
                                                  puVar13);
                                                  std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_490);
                                                  }
                                                  }
                                                  else {
                                                    if (puVar18 + 0xd6 != (uint *)(pcVar15 + 0x20))
                                                    {
                                                      FUN_140004d38(puVar18 + 0xd6,pcVar15 + 0x20,0,
                                                                    0xffffffffffffffff);
                                                    }
                                                    DAT_14040b9f0 = DAT_14040b9f0 + 0x43;
                                                  }
                                                  }
                                                  else {
                                                    pcVar19 = pcVar15 + 0x20;
                                                    if (0xf < *(ulonglong *)(pcVar15 + 0x38)) {
                                                      pcVar19 = *(char **)pcVar19;
                                                    }
                                                    uVar8 = FID_conflict_atoi(pcVar19);
                                                    puVar18[0xd5] = uVar8;
                                                  }
                                                  }
                                                  else {
                                                    pcVar19 = pcVar15 + 0x20;
                                                    if (0xf < *(ulonglong *)(pcVar15 + 0x38)) {
                                                      pcVar19 = *(char **)pcVar19;
                                                    }
                                                    uVar8 = FID_conflict_atoi(pcVar19);
                                                    puVar18[0xd4] = uVar8;
                                                  }
                                                  }
                                                  else {
                                                    uVar12 = 1;
                                                    plVar16 = local_4e0;
                                                    if (1 < (ulonglong)
                                                            ((longlong)local_508 - (longlong)pcVar15
                                                            >> 5)) {
                                                      do {
                                                        uVar7 = (uint)uVar12;
                                                        pcVar19 = pcVar15 + uVar12 * 0x20;
                                                        cVar4 = FUN_1401b4fbc(pcVar19,
                                                  "MULTI_ANIM_START");
                                                  if (cVar4 == '\0') {
                                                    cVar4 = FUN_1401b4fbc(pcVar19,
                                                  "MULTI_ANIM2_START");
                                                  if (cVar4 != '\0') {
                                                    DAT_14040b9f0 = DAT_14040b9f0 + 0x40;
                                                    puVar18[0xb9] = puVar18[0xb9] | 0x20;
                                                    DAT_14040b9f0 = DAT_14040b9f0 + 1;
                                                    std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            ((
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)local_4b0,"");
                                                  DAT_14040b9f0 =
                                                       DAT_14040b9f0 -
                                                       ((int)DAT_14040b9ec + (int)DAT_14040b9f4);
                                                  while( true ) {
                                                    uVar7 = uVar7 + 1;
                                                    pcVar15 = local_510 + (ulonglong)uVar7 * 0x20;
                                                    cVar4 = FUN_1401f34a4(pcVar15,"MULTI_ANIM2_END")
                                                    ;
                                                    if (cVar4 == '\0') break;
                                                    uVar11 = FUN_140031458(local_490,pcVar15);
                                                    FUN_1400149a8(local_4b0,uVar11);
                                                    std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_490);
                                                  DAT_14040b9f0 = DAT_14040b9f0 + 1;
                                                  }
                                                  if ((char **)(puVar18 + 0xc2) != local_4b0) {
                                                    FUN_140004d38(puVar18 + 0xc2,local_4b0,0,
                                                                  0xffffffffffffffff);
                                                  }
                                                  goto LAB_140277ffb;
                                                  }
                                                  cVar4 = FUN_1401b4fbc(pcVar19,"PING_PONG_ANIM");
                                                  if (cVar4 == '\0') {
                                                    cVar4 = FUN_1401b4fbc(pcVar19,"OVERLAY_OBJECT");
                                                    pcVar2 = local_510;
                                                    if (cVar4 == '\0') {
                                                      cVar4 = FUN_1401b4fbc(pcVar19,"OFFSET_UP");
                                                      if (cVar4 == '\0') {
                                                        cVar4 = FUN_1401b4fbc(pcVar19,"DUAL_LAYER");
                                                        if (cVar4 != '\0') {
                                                          puVar18[0xb9] = puVar18[0xb9] | 0x10;
                                                          std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_490,",");
                                                  uVar7 = uVar7 + 1;
                                                  FUN_14008d238(local_4b0,
                                                                local_510 + (ulonglong)uVar7 * 0x20,
                                                                local_490);
                                                  std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_490);
                                                  pcVar15 = local_4b0[0];
                                                  if (0xf < *(ulonglong *)(local_4b0[0] + 0x18)) {
                                                    pcVar15 = *(char **)local_4b0[0];
                                                  }
                                                  uVar8 = FID_conflict_atoi(pcVar15);
                                                  pcVar15 = local_4b0[0] + 0x20;
                                                  if (0xf < *(ulonglong *)(local_4b0[0] + 0x38)) {
                                                    pcVar15 = *(char **)pcVar15;
                                                  }
                                                  uVar10 = FID_conflict_atoi(pcVar15);
                                                  puVar18[0xd2] = uVar8;
                                                  puVar18[0xd3] = uVar10;
                                                  FUN_14000bc94(local_4b0);
                                                  pcVar15 = local_510;
                                                  goto LAB_1402783db;
                                                  }
                                                  cVar4 = FUN_1401b4fbc(pcVar19,"USE_SKIN_TINT");
                                                  if (cVar4 == '\0') {
                                                    cVar4 = FUN_1401b4fbc(pcVar19,"SEED_TINT_LAYER1"
                                                                         );
                                                    if (cVar4 == '\0') {
                                                      cVar4 = FUN_1401b4fbc(pcVar19,
                                                  "SEED_TINT_LAYER2");
                                                  if (cVar4 == '\0') {
                                                    cVar4 = FUN_1401b4fbc(pcVar19,
                                                  "RAINBOW_TINT_LAYER1");
                                                  if (cVar4 == '\0') {
                                                    cVar4 = FUN_1401b4fbc(pcVar19,
                                                  "RAINBOW_TINT_LAYER2");
                                                  if (cVar4 == '\0') {
                                                    cVar4 = FUN_1401b4fbc(pcVar19,&DAT_1403669f4);
                                                    if (cVar4 == '\0') {
                                                      cVar4 = FUN_1401b4fbc(pcVar19,"NO_ARMS");
                                                      if (cVar4 == '\0') {
                                                        cVar4 = FUN_1401b4fbc(pcVar19,
                                                  "RENDER_OFFHAND");
                                                  if (cVar4 == '\0') {
                                                    cVar4 = FUN_1401b4fbc(pcVar19,"FRONT_ARM_PUNCH")
                                                    ;
                                                    if (cVar4 == '\0') {
                                                      cVar4 = FUN_1401b4fbc(pcVar19,
                                                  "SLOWFALL_OBJECT");
                                                  if (cVar4 == '\0') {
                                                    cVar4 = FUN_1401b4fbc(pcVar19,
                                                  "REPLACEMENT_SPRITE");
                                                  if (cVar4 == '\0') {
                                                    cVar4 = FUN_1401b4fbc(pcVar19,"ORB_FLOAT");
                                                    if (cVar4 != '\0') {
                                                      puVar18[0xb9] = puVar18[0xb9] | 0x40000;
                                                      DAT_14040b9f0 =
                                                           DAT_14040b9f0 -
                                                           ((int)DAT_14040b9ec + (int)DAT_14040b9f4)
                                                      ;
                                                      pcVar15 = local_510;
                                                    }
                                                  }
                                                  else {
                                                    DAT_14040b9f0 = DAT_14040b9f0 + 9;
                                                    puVar18[0xb9] = puVar18[0xb9] | 0x20000;
                                                    pcVar15 = local_510;
                                                  }
                                                  }
                                                  else {
                                                    DAT_14040b9f4 = DAT_14040b9f4 + 132499.0;
                                                    puVar18[0xb9] = puVar18[0xb9] | 0x10000;
                                                    pcVar15 = local_510;
                                                  }
                                                  goto LAB_1402783db;
                                                  }
                                                  uVar8 = 0x4000;
                                                  }
                                                  else {
                                                    uVar8 = 0x8000;
                                                  }
                                                  }
                                                  else {
                                                    uVar8 = 0x2000;
                                                  }
                                                  }
                                                  else {
                                                    uVar8 = 0x1000;
                                                  }
                                                  }
                                                  else {
                                                    uVar8 = 0x800;
                                                  }
                                                  }
                                                  else {
                                                    uVar8 = 0x400;
                                                  }
                                                  }
                                                  else {
                                                    uVar8 = 0x200;
                                                  }
                                                  }
                                                  else {
                                                    uVar8 = 0x100;
                                                  }
                                                  }
                                                  else {
                                                    uVar8 = 0x80;
                                                  }
                                                  }
                                                  else {
                                                    uVar8 = 8;
                                                  }
                                                  goto LAB_140278102;
                                                  }
                                                  DAT_14040b9f4 = DAT_14040b9f4 + 189066.0;
                                                  puVar18[0xb9] = puVar18[0xb9] | 4;
                                                  uVar7 = uVar7 + 1;
                                                  puVar20 = (uint *)(local_510 +
                                                                    (ulonglong)uVar7 * 0x20);
                                                  cVar4 = FUN_1401f34a4(puVar20,&DAT_140365e9f);
                                                  pcVar15 = pcVar2;
                                                  if ((cVar4 != '\0') && (puVar18 + 0xca != puVar20)
                                                     ) {
                                                    FUN_140004d38(puVar18 + 0xca,puVar20,0,
                                                                  0xffffffffffffffff);
                                                    pcVar15 = local_510;
                                                  }
                                                  }
                                                  else {
                                                    uVar8 = 2;
LAB_140278102:
                                                    puVar18[0xb9] = puVar18[0xb9] | uVar8;
                                                    pcVar15 = local_510;
                                                  }
                                                  }
                                                  else {
                                                    puVar18[0xb9] = puVar18[0xb9] | 1;
                                                    iVar9 = FUN_1402d3d58();
                                                    if (iVar9 % 100 == 0x14) {
                                                      DAT_14040b9f4 =
                                                           DAT_14040b9f4 + (float)(int)DAT_14040b9ec
                                                      ;
                                                    }
                                                    std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            ((
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)local_4b0,"");
                                                  while( true ) {
                                                    uVar7 = uVar7 + 1;
                                                    pcVar15 = local_510 + (ulonglong)uVar7 * 0x20;
                                                    cVar4 = FUN_1401f34a4(pcVar15,"MULTI_ANIM_END");
                                                    if (cVar4 == '\0') break;
                                                    uVar11 = FUN_140031458(local_490,pcVar15);
                                                    FUN_1400149a8(local_4b0,uVar11);
                                                    std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_490);
                                                  }
                                                  if ((char **)(puVar18 + 0xba) != local_4b0) {
                                                    FUN_140004d38(puVar18 + 0xba,local_4b0,0,
                                                                  0xffffffffffffffff);
                                                  }
LAB_140277ffb:
                                                  std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            ((
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)local_4b0);
                                                  pcVar15 = local_510;
                                                  }
LAB_1402783db:
                                                  uVar12 = (ulonglong)(uVar7 + 1);
                                                  plVar16 = local_4e0;
                                                  uVar7 = local_518;
                                                  } while (uVar12 < (ulonglong)
                                                                    ((longlong)local_508 -
                                                                     (longlong)pcVar15 >> 5));
                                                  }
                                                  }
                                                }
                                              }
                                              else {
                                                DAT_14040b9f4 = DAT_14040b9f4 + 1.0;
                                              }
                                            }
                                            else {
                                              if ((ulonglong)
                                                  ((longlong)local_508 - (longlong)pcVar15 >> 5) < 8
                                                 ) {
                                                pcVar15 = "Malformed setup_provider on line %d";
                                                goto LAB_140278731;
                                              }
                                              if (puVar18 + 0x3a != (uint *)(pcVar15 + 0x20)) {
                                                FUN_140004d38(puVar18 + 0x3a,pcVar15 + 0x20,0,
                                                              0xffffffffffffffff);
                                                pcVar15 = local_510;
                                              }
                                              pcVar19 = pcVar15 + 0x40;
                                              if (0xf < *(ulonglong *)(pcVar15 + 0x58)) {
                                                pcVar19 = *(char **)pcVar19;
                                              }
                                              uVar8 = FID_conflict_atoi(pcVar19);
                                              puVar18[0x43] = uVar8;
                                              pcVar15 = local_510 + 0x60;
                                              if (0xf < *(ulonglong *)(local_510 + 0x78)) {
                                                pcVar15 = *(char **)pcVar15;
                                              }
                                              iVar9 = FID_conflict_atoi(pcVar15);
                                              *(char *)(puVar18 + 0x70) = (char)iVar9;
                                              pcVar15 = local_510 + 0x80;
                                              if (0xf < *(ulonglong *)(local_510 + 0x98)) {
                                                pcVar15 = *(char **)pcVar15;
                                              }
                                              iVar9 = FID_conflict_atoi(pcVar15);
                                              *(char *)((longlong)puVar18 + 0x1c1) = (char)iVar9;
                                              DAT_14040b9f4 = DAT_14040b9f4 + 197468.0;
                                              pcVar15 = local_510 + 0xa0;
                                              if (0xf < *(ulonglong *)(local_510 + 0xb8)) {
                                                pcVar15 = *(char **)pcVar15;
                                              }
                                              iVar9 = FID_conflict_atoi(pcVar15);
                                              *(short *)((longlong)puVar18 + 0x1c2) = (short)iVar9;
                                              DAT_14040b9f4 = DAT_14040b9f4 + 9.0;
                                              *(undefined1 *)(puVar18 + 0x72) = 3;
                                              pcVar15 = local_510 + 0xc0;
                                              if (0xf < *(ulonglong *)(local_510 + 0xd8)) {
                                                pcVar15 = *(char **)pcVar15;
                                              }
                                              iVar9 = FID_conflict_atoi(pcVar15);
                                              puVar18[0x34] = iVar9 * 0x3c;
                                              pcVar15 = local_510 + 0xe0;
                                              if (0xf < *(ulonglong *)(local_510 + 0xf8)) {
                                                pcVar15 = *(char **)pcVar15;
                                              }
                                              dVar21 = (double)FUN_1402d8830(pcVar15);
                                              puVar18[0x71] = (uint)(float)dVar21;
                                              if (DAT_14040b9f4 < 60.6387) {
                                                DAT_14040b9f0 = DAT_14040b9f0 - DAT_14040b9ec;
                                              }
                                            }
                                          }
                                          else {
                                            DAT_14040b9f4 = DAT_14040b9f4 + 187127.0;
                                            if ((ulonglong)
                                                ((longlong)local_508 - (longlong)pcVar15 >> 5) < 5)
                                            {
                                              pcVar15 = "Malformed goodie info on line %d";
LAB_140278731:
                                              FUN_140006740(pcVar15,puVar20);
                                              goto LAB_140278758;
                                            }
                                            DAT_14040b9f0 = DAT_14040b9f0 + 1;
                                            if (*(short *)((longlong)puVar18 + 0x1c2) != 0) {
                                              if (*(short *)((longlong)puVar18 + 0x1ce) != 0) {
                                                FUN_140006740("More than 2 goodies added to item %d"
                                                              ,*puVar18);
                                                DAT_14040b9f4 = DAT_14040b9f4 + 1.0;
                                                goto LAB_140278758;
                                              }
                                              lVar14 = 1;
                                            }
                                            pcVar19 = pcVar15 + 0x20;
                                            if (0xf < *(ulonglong *)(pcVar15 + 0x38)) {
                                              pcVar19 = *(char **)pcVar19;
                                            }
                                            iVar9 = FID_conflict_atoi(pcVar19);
                                            *(char *)(puVar18 + lVar14 * 3 + 0x70) = (char)iVar9;
                                            pcVar15 = local_510 + 0x40;
                                            if (0xf < *(ulonglong *)(local_510 + 0x58)) {
                                              pcVar15 = *(char **)pcVar15;
                                            }
                                            iVar9 = FID_conflict_atoi(pcVar15);
                                            *(byte *)((longlong)puVar18 + lVar14 * 0xc + 0x1c1) =
                                                 (byte)iVar9;
                                            if ((byte)iVar9 < (byte)puVar18[lVar14 * 3 + 0x70]) {
                                              DAT_14040b9f0 = DAT_14040b9f0 + 0x15;
                                              FUN_140006740(
                                                  "Goodie has smaller maxCount than minCount for item %d"
                                                  ,*puVar18);
                                              DAT_14040b9f0 = DAT_14040b9f0 + 1;
                                              goto LAB_140278758;
                                            }
                                            pcVar15 = local_510 + 0x60;
                                            if (0xf < *(ulonglong *)(local_510 + 0x78)) {
                                              pcVar15 = *(char **)pcVar15;
                                            }
                                            iVar9 = FID_conflict_atoi(pcVar15);
                                            *(short *)((longlong)puVar18 + lVar14 * 0xc + 0x1c2) =
                                                 (short)iVar9;
                                            pcVar15 = local_510 + 0x80;
                                            if (0xf < *(ulonglong *)(local_510 + 0x98)) {
                                              pcVar15 = *(char **)pcVar15;
                                            }
                                            dVar21 = (double)FUN_1402d8830(pcVar15);
                                            puVar18[lVar14 * 3 + 0x71] = (uint)(float)dVar21;
                                            *(undefined1 *)(puVar18 + lVar14 * 3 + 0x72) = 0;
                                            DAT_14040b9f4 = DAT_14040b9f4 + 0.0;
                                            iVar9 = 5;
                                            pcVar15 = local_510;
                                            uVar7 = local_518;
                                            if (5 < (int)((longlong)local_508 - (longlong)local_510
                                                         >> 5)) {
                                              do {
                                                cVar4 = FUN_1401b4fbc(pcVar15 + (longlong)iVar9 *
                                                                                0x20,"NO_BREAK");
                                                if (cVar4 != '\0') {
                                                  *(byte *)(puVar18 + lVar14 * 3 + 0x72) =
                                                       (byte)puVar18[lVar14 * 3 + 0x72] | 1;
                                                  pcVar15 = local_510;
                                                }
                                                cVar4 = FUN_1401b4fbc(pcVar15 + (longlong)iVar9 *
                                                                                0x20,"NO_HARVEST");
                                                if (cVar4 != '\0') {
                                                  *(byte *)(puVar18 + lVar14 * 3 + 0x72) =
                                                       (byte)puVar18[lVar14 * 3 + 0x72] | 2;
                                                  pcVar15 = local_510;
                                                }
                                                iVar9 = iVar9 + 1;
                                                plVar16 = local_4e0;
                                                uVar7 = local_518;
                                              } while (iVar9 < (int)((longlong)local_508 -
                                                                     (longlong)pcVar15 >> 5));
                                            }
                                          }
                                        }
                                        else {
                                          uVar12 = (longlong)local_508 - (longlong)pcVar15 >> 5;
                                          if (0xf < uVar12) {
                                            DAT_14040b9f4 = DAT_14040b9f4 + 1.0;
                                            FUN_140006740(
                                                  "Malformed set_client_data , only %2 client data is supported info on line %d"
                                                  ,puVar20,0xf);
                                            goto LAB_140278758;
                                          }
                                          if (1 < uVar12) {
                                            lVar14 = 0x20;
                                            puVar20 = puVar18 + 0x1e;
                                            do {
                                              DAT_14040b9f0 = DAT_14040b9f0 + 0x48;
                                              pcVar15 = pcVar15 + lVar14;
                                              if (0xf < *(ulonglong *)(pcVar15 + 0x18)) {
                                                pcVar15 = *(char **)pcVar15;
                                              }
                                              uVar7 = FID_conflict_atoi(pcVar15);
                                              *puVar20 = uVar7;
                                              if (DAT_14040b9f4 < 2.80981) {
                                                DAT_14040b9f0 = DAT_14040b9f0 - DAT_14040b9ec;
                                              }
                                              iVar9 = iVar9 + 1;
                                              puVar20 = puVar20 + 1;
                                              lVar14 = lVar14 + 0x20;
                                              pcVar15 = local_510;
                                              puVar18 = local_4f0;
                                              plVar16 = local_4e0;
                                              uVar7 = local_518;
                                            } while ((ulonglong)(longlong)iVar9 <
                                                     (ulonglong)
                                                     ((longlong)local_508 - (longlong)local_510 >> 5
                                                     ));
                                          }
                                        }
                                      }
                                      else {
                                        if ((ulonglong)
                                            ((longlong)local_508 - (longlong)pcVar15 >> 5) < 0xb) {
                                          FUN_140006740("Malformed tile info on line %d",puVar20);
                                          goto LAB_1402785f5;
                                        }
                                        pcVar19 = pcVar15 + 0x20;
                                        if (0xf < *(ulonglong *)(pcVar15 + 0x38)) {
                                          pcVar19 = *(char **)pcVar19;
                                        }
                                        uVar7 = FID_conflict_atoi(pcVar19);
                                        lVar17 = SUB168(SEXT816(-0x6c657a3bf6c657a3) *
                                                        SEXT816(plVar16[1] - *plVar16),8) +
                                                 (plVar16[1] - *plVar16);
                                        local_4f8 = uVar7;
                                        if ((int)uVar7 < (int)(lVar17 >> 9) - (int)(lVar17 >> 0x3f))
                                        {
                                          puVar18 = (uint *)((longlong)(int)uVar7 * 0x378 + *plVar16
                                                            );
                                          *(undefined2 *)((longlong)puVar18 + 0x72) = 0;
                                          local_4f0 = puVar18;
                                        }
                                        else {
                                          DAT_14040b9f0 = DAT_14040b9f0 + 0x39;
                                          uVar11 = FUN_1402829ec(local_428);
                                          FUN_140284b9c(plVar16,uVar11);
                                          FUN_140282dd4(local_428);
                                          lVar17 = SUB168(SEXT816(-0x6c657a3bf6c657a3) *
                                                          SEXT816(plVar16[1] - *plVar16),8) +
                                                   (plVar16[1] - *plVar16);
                                          uVar7 = ((int)(lVar17 >> 9) - (int)(lVar17 >> 0x3f)) - 1;
                                          DAT_14040b9f0 = DAT_14040b9f0 + 1;
                                          puVar18 = (uint *)((longlong)(int)uVar7 * 0x378 + *plVar16
                                                            );
                                          pcVar15 = local_510 + 0x20;
                                          if (0xf < *(ulonglong *)(local_510 + 0x38)) {
                                            pcVar15 = *(char **)pcVar15;
                                          }
                                          local_4f8 = uVar7;
                                          local_4f0 = puVar18;
                                          uVar8 = FID_conflict_atoi(pcVar15);
                                          if (uVar7 != uVar8) {
                                            plVar16 = (longlong *)(local_510 + 0x20);
                                            if (0xf < *(ulonglong *)(local_510 + 0x38)) {
                                              plVar16 = (longlong *)*plVar16;
                                            }
                                            FUN_140006740(
                                                  "ItemID\'s must be in order! itemID=%d pieces[1]=%s"
                                                  ,uVar7,plVar16);
                                            DAT_14040b9f0 = DAT_14040b9f0 + 0xb;
                                            FUN_14000bc94(&local_510);
                                            param_3 = local_4e8;
                                            goto LAB_1402787fd;
                                          }
                                        }
                                        puVar18[3] = 4;
                                        FUN_140004e60(puVar18 + 0x44,"No info.",8);
                                        *puVar18 = uVar7;
                                        if (puVar18 + 4 != (uint *)(local_510 + 0x40)) {
                                          FUN_140004d38(puVar18 + 4,local_510 + 0x40,0,
                                                        0xffffffffffffffff);
                                        }
                                        uVar8 = FUN_14027e060(local_510 + 0x60);
                                        puVar18[1] = uVar8;
                                        uVar8 = FUN_14027fc1c(local_510 + 0x80);
                                        puVar18[0x16] = uVar8;
                                        uVar8 = FUN_14027f68c(local_510 + 0xa0);
                                        puVar18[0x19] = uVar8;
                                        pcVar15 = local_510 + 0xc0;
                                        if (0xf < *(ulonglong *)(local_510 + 0xd8)) {
                                          pcVar15 = *(char **)pcVar15;
                                        }
                                        iVar9 = FID_conflict_atoi(pcVar15);
                                        *(char *)(puVar18 + 0x18) = (char)iVar9;
                                        pcVar15 = local_510 + 0xe0;
                                        if (0xf < *(ulonglong *)(local_510 + 0xf8)) {
                                          pcVar15 = *(char **)pcVar15;
                                        }
                                        iVar9 = FID_conflict_atoi(pcVar15);
                                        *(char *)((longlong)puVar18 + 0x61) = (char)iVar9;
                                        if (puVar18 + 0xe != (uint *)(local_510 + 0x100)) {
                                          FUN_140004d38(puVar18 + 0xe,local_510 + 0x100,0,
                                                        0xffffffffffffffff);
                                        }
                                        pcVar15 = local_510 + 0x120;
                                        if (0xf < *(ulonglong *)(local_510 + 0x138)) {
                                          pcVar15 = *(char **)pcVar15;
                                        }
                                        uVar8 = FID_conflict_atoi(pcVar15);
                                        puVar18[0xc] = uVar8;
                                        uVar8 = FUN_14027f96c(local_510 + 0x140);
                                        puVar18[0x2f] = uVar8;
                                        *(undefined1 *)(puVar18 + 0x36) = 1;
                                        pcVar15 = local_510 + 0x160;
                                        if (0xf < *(ulonglong *)(local_510 + 0x178)) {
                                          pcVar15 = *(char **)pcVar15;
                                        }
                                        uVar8 = FID_conflict_atoi(pcVar15);
                                        puVar18[2] = uVar8;
                                        pcVar15 = local_510 + 0x180;
                                        if (0xf < *(ulonglong *)(local_510 + 0x198)) {
                                          pcVar15 = *(char **)pcVar15;
                                        }
                                        uVar8 = FID_conflict_atoi(pcVar15);
                                        puVar18[0x4e] = uVar8;
                                        *(ushort *)((longlong)puVar18 + 0x72) =
                                             *(ushort *)((longlong)puVar18 + 0x72) | 4;
                                        FUN_140278f10(local_4d8,uVar7);
                                        DAT_14040b9f0 =
                                             DAT_14040b9f0 -
                                             ((int)DAT_14040b9ec + (int)DAT_14040b9f4);
                                        uVar7 = local_518;
                                      }
                                    }
                                    else {
                                      pcVar19 = pcVar15 + 0x20;
                                      if (0xf < *(ulonglong *)(pcVar15 + 0x38)) {
                                        pcVar19 = *(char **)pcVar19;
                                      }
                                      iVar9 = FID_conflict_atoi(pcVar19);
                                      pcVar15 = local_510 + 0x40;
                                      if (0xf < *(ulonglong *)(local_510 + 0x58)) {
                                        pcVar15 = *(char **)pcVar15;
                                      }
                                      iVar6 = FID_conflict_atoi(pcVar15);
                                      for (; uVar7 = local_518, iVar9 <= iVar6; iVar9 = iVar9 + 2) {
                                        if (DAT_14040b9f4 < 174.802) {
                                          DAT_14040b9f0 = DAT_14040b9f0 - DAT_14040b9ec;
                                        }
                                        uVar11 = FUN_1402829ec(local_428);
                                        FUN_140284b9c(plVar16,uVar11);
                                        FUN_140282dd4(local_428);
                                        lVar14 = SUB168(SEXT816(-0x6c657a3bf6c657a3) *
                                                        SEXT816(plVar16[1] - *plVar16),8) +
                                                 (plVar16[1] - *plVar16);
                                        uVar7 = ((int)(lVar14 >> 9) - (int)(lVar14 >> 0x3f)) - 1;
                                        puVar18 = (uint *)((longlong)(int)uVar7 * 0x378 + *plVar16);
                                        *puVar18 = uVar7;
                                        local_4f8 = uVar7;
                                        local_4f0 = puVar18;
                                        uVar11 = FUN_140031558(local_4b0,iVar9);
                                        uVar11 = FUN_1400118c4(local_490,"null_item",uVar11);
                                        FID_conflict_operator_(puVar18 + 4,uVar11);
                                        std::
                                        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                        ::
                                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  (local_490);
                                        std::
                                        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                        ::
                                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ((
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)local_4b0);
                                        *(undefined2 *)((longlong)puVar18 + 0x72) = 0x514;
                                        *(undefined1 *)(puVar18 + 0x1c) = 1;
                                        puVar18[0x4e] = 0;
                                        puVar18[0x2e] = 2;
                                        DAT_14040b9f4 = DAT_14040b9f4 + 4.0;
                                        FUN_140004e60(puVar18 + 0xe,"tiles_page1.rttex",0x11);
                                        FUN_140278f10(local_4d8,uVar7);
                                      }
                                    }
                                  }
                                  else {
                                    if (DAT_14040b9f4 < 87.883) {
                                      DAT_14040b9f0 = DAT_14040b9f0 - DAT_14040b9ec;
                                    }
                                    lVar14 = (longlong)(int)local_4f8 * 0x378;
                                    pcVar19 = (char *)(*plVar16 + 0x140 + lVar14);
                                    if (pcVar19 != pcVar15 + 0x20) {
                                      FUN_140004d38(pcVar19,pcVar15 + 0x20,0,0xffffffffffffffff);
                                      pcVar15 = local_510;
                                    }
                                    pcVar19 = (char *)(*plVar16 + 0x160 + lVar14);
                                    if (pcVar19 != pcVar15 + 0x40) {
                                      FUN_140004d38(pcVar19,pcVar15 + 0x40,0,0xffffffffffffffff);
                                      pcVar15 = local_510;
                                    }
                                    pcVar19 = (char *)(*plVar16 + 0x180 + lVar14);
                                    if (pcVar19 != pcVar15 + 0x60) {
                                      FUN_140004d38(pcVar19,pcVar15 + 0x60,0,0xffffffffffffffff);
                                      pcVar15 = local_510;
                                    }
                                    pcVar19 = (char *)(*plVar16 + 0x1a0 + lVar14);
                                    if (pcVar19 != pcVar15 + 0x80) {
                                      FUN_140004d38(pcVar19,pcVar15 + 0x80,0,0xffffffffffffffff);
                                    }
                                    uVar11 = FUN_14026ef54();
                                    lVar14 = FUN_14026e29c(uVar11,local_4f8);
                                    uVar7 = local_518;
                                    if (lVar14 != 0) {
                                      if ((char *)(lVar14 + 8) != local_510 + 0x20) {
                                        FUN_140004d38((char *)(lVar14 + 8),local_510 + 0x20,0,
                                                      0xffffffffffffffff);
                                      }
                                      if ((char *)(lVar14 + 0x28) != local_510 + 0x40) {
                                        FUN_140004d38((char *)(lVar14 + 0x28),local_510 + 0x40,0,
                                                      0xffffffffffffffff);
                                      }
                                      DAT_14040b9f0 = DAT_14040b9f0 + 1;
                                      if ((char *)(lVar14 + 0x48) != local_510 + 0x60) {
                                        FUN_140004d38((char *)(lVar14 + 0x48),local_510 + 0x60,0,
                                                      0xffffffffffffffff);
                                      }
                                      uVar7 = local_518;
                                      if ((char *)(lVar14 + 0x68) != local_510 + 0x80) {
                                        FUN_140004d38((char *)(lVar14 + 0x68),local_510 + 0x80,0,
                                                      0xffffffffffffffff);
                                        uVar7 = local_518;
                                      }
                                    }
                                  }
                                }
                                else {
                                  DAT_14040b9f0 = DAT_14040b9f0 + 1;
                                  pcVar19 = pcVar15 + 0x20;
                                  if (0xf < *(ulonglong *)(pcVar15 + 0x38)) {
                                    pcVar19 = *(char **)pcVar19;
                                  }
                                  local_4f8 = FID_conflict_atoi(pcVar19);
                                  DAT_14040b9f4 = DAT_14040b9f4 + 1.0;
                                  lVar14 = (longlong)(int)local_4f8;
                                  pcVar15 = (char *)(*plVar16 + 0xe8 + lVar14 * 0x378);
                                  if (pcVar15 != local_510 + 0x40) {
                                    FUN_140004d38(pcVar15,local_510 + 0x40,0,0xffffffffffffffff);
                                  }
                                  pcVar15 = local_510 + 0x80;
                                  if (0xf < *(ulonglong *)(local_510 + 0x98)) {
                                    pcVar15 = *(char **)pcVar15;
                                  }
                                  lVar17 = *plVar16;
                                  iVar9 = FID_conflict_atoi(pcVar15);
                                  *(int *)(lVar14 * 0x378 + 0x10c + lVar17) = iVar9;
                                  uVar7 = local_518;
                                }
                              }
                              else {
                                iVar9 = FUN_1402d3d58();
                                if (iVar9 % 100 == 6) {
                                  DAT_14040b9f4 = DAT_14040b9f4 + (float)(int)DAT_14040b9ec;
                                }
                                pcVar15 = local_510 + 0x40;
                                if (0xf < *(ulonglong *)(local_510 + 0x58)) {
                                  pcVar15 = *(char **)pcVar15;
                                }
                                pcVar19 = local_510 + 0x20;
                                if (0xf < *(ulonglong *)(local_510 + 0x38)) {
                                  pcVar19 = *(char **)pcVar19;
                                }
                                iVar9 = FID_conflict_atoi(pcVar19);
                                lVar14 = *plVar16;
                                iVar6 = FID_conflict_atoi(pcVar15);
                                *(char *)((longlong)iVar9 * 0x378 + lVar14 + 0xe2) = (char)iVar6;
                                uVar7 = local_518;
                              }
                            }
                            else {
                              DAT_14040b9f4 = DAT_14040b9f4 + 3.0;
                              pcVar19 = pcVar15 + 0x20;
                              if (0xf < *(ulonglong *)(pcVar15 + 0x38)) {
                                pcVar19 = *(char **)pcVar19;
                              }
                              lVar17 = (longlong)(int)local_4f8;
                              lVar14 = *plVar16;
                              iVar9 = FID_conflict_atoi(pcVar19);
                              *(short *)(lVar17 * 0x378 + 0xe0 + lVar14) = (short)iVar9;
                              DAT_14040b9f0 = DAT_14040b9f0 + 1;
                              uVar7 = local_518;
                              if (((local_4f8 & 1) == 0) &&
                                 (lVar14 = SUB168(SEXT816(-0x6c657a3bf6c657a3) *
                                                  SEXT816(plVar16[1] - *plVar16),8) +
                                           (plVar16[1] - *plVar16),
                                 (int)local_4f8 < ((int)(lVar14 >> 9) - (int)(lVar14 >> 0x3f)) + -1)
                                 ) {
                                *(undefined2 *)
                                 ((longlong)(int)(local_4f8 + 1) * 0x378 + 0xe0 + *plVar16) =
                                     *(undefined2 *)(*plVar16 + 0xe0 + lVar17 * 0x378);
                              }
                            }
                          }
                          else {
                            puVar18 = (uint *)((longlong)(int)local_4f8 * 0x378 + *plVar16);
                            DAT_14040b9f0 = DAT_14040b9f0 + 0x50;
                            iVar9 = 1;
                            lVar14 = 0x20;
                            local_4f0 = puVar18;
                            do {
                              if (puVar18 != (uint *)0x0) {
                                pcVar19 = pcVar15 + (longlong)iVar9 * 0x20;
                                cVar4 = FUN_1401b4fbc(pcVar19,"ROBOT_DEADLY");
                                if (cVar4 == '\0') {
                                  cVar4 = FUN_1401b4fbc(pcVar19,"ROBOT_SHOOT_LEFT");
                                  if (cVar4 == '\0') {
                                    cVar4 = FUN_1401b4fbc(pcVar19,"ROBOT_SHOOT_RIGHT");
                                    if (cVar4 == '\0') {
                                      cVar4 = FUN_1401b4fbc(pcVar19,"ROBOT_SHOOT_DOWN");
                                      if (cVar4 == '\0') {
                                        cVar4 = FUN_1401b4fbc(pcVar19,"ROBOT_SHOOT_UP");
                                        if (cVar4 == '\0') {
                                          cVar4 = FUN_1401b4fbc(pcVar19,"ROBOT_CAN_SHOOT");
                                          if (cVar4 == '\0') {
                                            cVar4 = FUN_1401b4fbc(pcVar19,"ROBOT_LAVA");
                                            if (cVar4 == '\0') {
                                              cVar4 = FUN_1401b4fbc(pcVar19,"ROBOT_POINTY");
                                              if (cVar4 == '\0') {
                                                cVar4 = FUN_1401b4fbc(pcVar19,"ROBOT_SHOOT_DEADLY");
                                                if (cVar4 == '\0') {
                                                  cVar4 = FUN_1401b4fbc(pcVar19,"GUILD_ITEM");
                                                  if (cVar4 == '\0') {
                                                    cVar4 = FUN_1401b4fbc(pcVar19,"GUILD_FLAG");
                                                    if (cVar4 == '\0') {
                                                      cVar4 = FUN_1401b4fbc(pcVar19,"STARSHIP_HELM")
                                                      ;
                                                      if (cVar4 == '\0') {
                                                        cVar4 = FUN_1401b4fbc(pcVar19,
                                                  "STARSHIP_REACTOR");
                                                  if (cVar4 == '\0') {
                                                    cVar4 = FUN_1401b4fbc(pcVar19,
                                                  "STARSHIP_VIEWSCREEN");
                                                  if (cVar4 == '\0') {
                                                    cVar4 = FUN_1401b4fbc(pcVar19,&DAT_14036644c);
                                                    if (cVar4 == '\0') {
                                                      cVar4 = FUN_1401b4fbc(pcVar19,
                                                  "TILE_DEADLY_IF_ON");
                                                  if (cVar4 == '\0') {
                                                    cVar4 = FUN_1401b4fbc(pcVar19,
                                                  "LONG_HAND_ITEM64x32");
                                                  if (cVar4 == '\0') {
                                                    cVar4 = FUN_1401b4fbc(pcVar19,"GEMLESS");
                                                    if (cVar4 == '\0') {
                                                      plVar16 = (longlong *)(pcVar15 + lVar14);
                                                      if (0xf < (ulonglong)plVar16[3]) {
                                                        plVar16 = (longlong *)*plVar16;
                                                      }
                                                      FUN_140006740(
                                                  "set_flags2 error, not defined flag %s",plVar16);
                                                  pcVar15 = local_510;
                                                  }
                                                  else {
                                                    puVar18[0x1d] = puVar18[0x1d] | 0x20000;
                                                    pcVar15 = local_510;
                                                  }
                                                  }
                                                  else {
                                                    puVar18[0x1d] = puVar18[0x1d] | 0x10000;
                                                    pcVar15 = local_510;
                                                  }
                                                  goto LAB_1402772d5;
                                                  }
                                                  uVar7 = 0x8000;
                                                  }
                                                  else {
                                                    uVar7 = 0x4000;
                                                  }
                                                  }
                                                  else {
                                                    uVar7 = 0x2000;
                                                  }
                                                  }
                                                  else {
                                                    uVar7 = 0x1000;
                                                  }
                                                  }
                                                  else {
                                                    uVar7 = 0x800;
                                                  }
                                                  }
                                                  else {
                                                    uVar7 = 0x400;
                                                  }
                                                  }
                                                  else {
                                                    uVar7 = 0x200;
                                                  }
                                                }
                                                else {
                                                  uVar7 = 0x100;
                                                }
                                              }
                                              else {
                                                uVar7 = 0x80;
                                              }
                                            }
                                            else {
                                              uVar7 = 0x40;
                                            }
                                            goto LAB_1402770e9;
                                          }
                                          puVar18[0x1d] = puVar18[0x1d] | 0x20;
                                          pcVar15 = local_510;
                                        }
                                        else {
                                          puVar18[0x1d] = puVar18[0x1d] | 0x10;
                                          pcVar15 = local_510;
                                        }
                                        goto LAB_1402772d5;
                                      }
                                      uVar7 = 8;
                                    }
                                    else {
                                      uVar7 = 4;
                                    }
                                  }
                                  else {
                                    uVar7 = 2;
                                  }
LAB_1402770e9:
                                  puVar18[0x1d] = puVar18[0x1d] | uVar7;
                                  pcVar15 = local_510;
                                }
                                else {
                                  puVar18[0x1d] = puVar18[0x1d] | 1;
                                  pcVar15 = local_510;
                                }
                              }
LAB_1402772d5:
                              iVar9 = iVar9 + 1;
                              lVar14 = lVar14 + 0x20;
                              plVar16 = local_4e0;
                              uVar7 = local_518;
                            } while ((iVar9 < 0xb) &&
                                    (cVar4 = FUN_1401b4fbc(pcVar15 + (longlong)iVar9 * 0x20,
                                                           &DAT_140365e7b), plVar16 = local_4e0,
                                    uVar7 = local_518, cVar4 == '\0'));
                          }
                        }
                        else {
                          puVar18 = (uint *)((longlong)(int)local_4f8 * 0x378 + *plVar16);
                          iVar9 = 1;
                          lVar14 = 0x20;
                          local_4f0 = puVar18;
                          do {
                            pcVar19 = pcVar15 + (longlong)iVar9 * 0x20;
                            cVar4 = FUN_1401b4fbc(pcVar19,"FLIPPABLE");
                            if (cVar4 != '\0') {
                              *(ushort *)((longlong)puVar18 + 0x72) =
                                   *(ushort *)((longlong)puVar18 + 0x72) | 1;
                              goto LAB_140277016;
                            }
                            cVar4 = FUN_1401b4fbc(pcVar19,"EDITABLE");
                            if (cVar4 == '\0') {
                              cVar4 = FUN_1401b4fbc(pcVar19,"SEEDLESS");
                              if (cVar4 != '\0') {
                                uVar5 = 4;
                                goto LAB_140276da2;
                              }
                              cVar4 = FUN_1401b4fbc(pcVar19,"PERMANENT");
                              if (cVar4 != '\0') {
                                uVar5 = 8;
                                goto LAB_140276da2;
                              }
                              cVar4 = FUN_1401b4fbc(pcVar19,"AUTOPICKUP");
                              if (cVar4 != '\0') {
                                uVar5 = 0x200;
                                goto LAB_140276da2;
                              }
                              cVar4 = FUN_1401b4fbc(pcVar19,"DROPLESS");
                              if (cVar4 != '\0') {
                                *(ushort *)((longlong)puVar18 + 0x72) =
                                     *(ushort *)((longlong)puVar18 + 0x72) | 0x10;
                                goto LAB_140277016;
                              }
                              cVar4 = FUN_1401b4fbc(pcVar19,"NOSELF");
                              if (cVar4 != '\0') {
                                uVar5 = 0x20;
                                goto LAB_140276da2;
                              }
                              cVar4 = FUN_1401b4fbc(pcVar19,"NOSHADOW");
                              if (cVar4 != '\0') {
                                uVar5 = 0x40;
                                goto LAB_140276da2;
                              }
                              cVar4 = FUN_1401b4fbc(pcVar19,"WORLDLOCKED");
                              if (cVar4 != '\0') {
                                uVar5 = 0x80;
                                goto LAB_140276da2;
                              }
                              cVar4 = FUN_1401b4fbc(pcVar19,"FOREGROUND");
                              if (cVar4 != '\0') {
                                uVar5 = 0x2000;
                                goto LAB_140276da2;
                              }
                              cVar4 = FUN_1401b4fbc(pcVar19,"RANDGROW");
                              if (cVar4 == '\0') {
                                cVar4 = FUN_1401b4fbc(pcVar19,&DAT_140365edc);
                                if (cVar4 == '\0') {
                                  cVar4 = FUN_1401b4fbc(pcVar19,"PUBLIC");
                                  if (cVar4 == '\0') {
                                    cVar4 = FUN_1401b4fbc(pcVar19,"HOLIDAY");
                                    if (cVar4 == '\0') {
                                      cVar4 = FUN_1401b4fbc(pcVar19,"UNTRADEABLE");
                                      if (cVar4 == '\0') {
                                        cVar4 = FUN_1401b4fbc(pcVar19,&DAT_140366174);
                                        if (cVar4 == '\0') {
                                          cVar4 = FUN_1401b4fbc(pcVar19,"SERVER_ALTMODE");
                                          if (cVar4 == '\0') {
                                            plVar16 = (longlong *)(pcVar15 + lVar14);
                                            if (0xf < (ulonglong)plVar16[3]) {
                                              plVar16 = (longlong *)*plVar16;
                                            }
                                            FUN_140006740("set_flags error, not defined flag %s",
                                                          plVar16);
                                            DAT_14040b9f4 = DAT_14040b9f4 + 6.0;
                                          }
                                          else {
                                            DAT_14040b9f4 = DAT_14040b9f4 + 4.0;
                                            *(ushort *)(puVar18 + 0x2d) = (ushort)puVar18[0x2d] | 1;
                                          }
                                        }
                                        else {
                                          DAT_14040b9f0 = DAT_14040b9f0 + 1;
                                          *(ushort *)((longlong)puVar18 + 0x72) =
                                               *(ushort *)((longlong)puVar18 + 0x72) | 0x100;
                                          puVar18[0x4d] = 0x1c;
                                          DAT_14040b9f4 = DAT_14040b9f4 + 7.0;
                                        }
                                        goto LAB_140277016;
                                      }
                                      uVar5 = 0x8000;
                                    }
                                    else {
                                      uVar5 = 0x4000;
                                    }
                                  }
                                  else {
                                    uVar5 = 0x1000;
                                  }
                                }
                                else {
                                  uVar5 = 0x400;
                                }
                                goto LAB_140276da2;
                              }
                              DAT_14040b9f0 = DAT_14040b9f0 + 1;
                              *(ushort *)((longlong)puVar18 + 0x72) =
                                   *(ushort *)((longlong)puVar18 + 0x72) | 0x800;
                              if (DAT_14040b9f4 < 163.731) {
                                DAT_14040b9f0 = DAT_14040b9f0 - DAT_14040b9ec;
                              }
                              puVar1 = (ushort *)
                                       ((longlong)(int)(*puVar18 + 1) * 0x378 +
                                        *(longlong *)(local_4d8 + 8) + 0x72);
                              *puVar1 = *puVar1 | 0x800;
                            }
                            else {
                              uVar5 = 2;
LAB_140276da2:
                              *(ushort *)((longlong)puVar18 + 0x72) =
                                   *(ushort *)((longlong)puVar18 + 0x72) | uVar5;
                            }
LAB_140277016:
                            pcVar15 = local_510;
                            iVar9 = iVar9 + 1;
                            lVar14 = lVar14 + 0x20;
                            plVar16 = local_4e0;
                            uVar7 = local_518;
                          } while ((iVar9 < 0xb) &&
                                  (cVar4 = FUN_1401b4fbc(local_510 + (longlong)iVar9 * 0x20,
                                                         &DAT_140365e7a), plVar16 = local_4e0,
                                  uVar7 = local_518, cVar4 == '\0'));
                        }
                      }
                      else {
                        puVar18 = (uint *)((longlong)(int)local_4f8 * 0x378 + *plVar16);
                        DAT_14040b9f0 = DAT_14040b9f0 - ((int)DAT_14040b9ec + (int)DAT_14040b9f4);
                        pcVar19 = pcVar15 + 0x20;
                        if (0xf < *(ulonglong *)(pcVar15 + 0x38)) {
                          pcVar19 = *(char **)pcVar19;
                        }
                        local_4f0 = puVar18;
                        uVar8 = FID_conflict_atoi(pcVar19);
                        puVar18[0x4d] = uVar8;
                      }
                    }
                    else {
                      puVar18 = (uint *)((longlong)(int)local_4f8 * 0x378 + *plVar16);
                      local_4f0 = puVar18;
                      if (puVar18 + 0x44 != (uint *)(pcVar15 + 0x20)) {
                        FUN_140004d38(puVar18 + 0x44,pcVar15 + 0x20,0,0xffffffffffffffff);
                      }
                    }
                  }
                  else {
                    uVar8 = FUN_14008d5fc(pcVar15 + 0x20);
                    puVar18[0x35] = uVar8;
                  }
                }
                else {
                  uVar8 = FUN_14008d5fc(pcVar15 + 0x20);
                  puVar18[0x17] = uVar8;
                }
              }
              else {
                pcVar19 = pcVar15 + 0x20;
                if (0xf < *(ulonglong *)(pcVar15 + 0x38)) {
                  pcVar19 = *(char **)pcVar19;
                }
                uVar7 = FID_conflict_atoi(pcVar19);
                puVar18 = (uint *)((longlong)(int)uVar7 * 0x378 + *plVar16);
                pcVar15 = local_510 + 0x60;
                if (0xf < *(ulonglong *)(local_510 + 0x78)) {
                  pcVar15 = *(char **)pcVar15;
                }
                local_4f8 = uVar7;
                local_4f0 = puVar18;
                iVar9 = FID_conflict_atoi(pcVar15);
                *(short *)(puVar18 + 0x33) = (short)iVar9;
                pcVar15 = local_510 + 0xa0;
                if (0xf < *(ulonglong *)(local_510 + 0xb8)) {
                  pcVar15 = *(char **)pcVar15;
                }
                iVar9 = FID_conflict_atoi(pcVar15);
                *(short *)((longlong)puVar18 + 0xce) = (short)iVar9;
                DAT_14040b9f0 = DAT_14040b9f0 - ((int)DAT_14040b9ec + (int)DAT_14040b9f4);
                pcVar15 = local_510 + 0xe0;
                if (0xf < *(ulonglong *)(local_510 + 0xf8)) {
                  pcVar15 = *(char **)pcVar15;
                }
                uVar8 = FID_conflict_atoi(pcVar15);
                puVar18[0x34] = uVar8;
                pcVar15 = local_510 + 0x120;
                if (0xf < *(ulonglong *)(local_510 + 0x138)) {
                  pcVar15 = *(char **)pcVar15;
                }
                uVar8 = FID_conflict_atoi(pcVar15);
                pcVar15 = local_510;
                puVar18[0x35] = uVar8;
                lVar14 = (longlong)(int)(uVar7 - 1) * 0x378;
                if ((*(byte *)(lVar14 + 0x72 + *plVar16) >> 2 & 1) != 0) {
                  *(ushort *)((longlong)puVar18 + 0x72) = *(ushort *)((longlong)puVar18 + 0x72) | 4;
                }
                if (((byte)((ushort)*(undefined2 *)(*plVar16 + 0x72 + lVar14) >> 10) & 1) != 0) {
                  *(ushort *)((longlong)puVar18 + 0x72) =
                       *(ushort *)((longlong)puVar18 + 0x72) | 0x400;
                }
                if (((byte)((ushort)*(undefined2 *)(lVar14 + 0x72 + *plVar16) >> 0xe) & 1) != 0) {
                  *(ushort *)((longlong)puVar18 + 0x72) =
                       *(ushort *)((longlong)puVar18 + 0x72) | 0x4000;
                }
                local_4a0 = 0;
                local_498 = 0;
                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                          ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                           local_4b0,false,0);
                FUN_140004d38(local_4b0,pcVar15 + 0x160,0,0xffffffffffffffff);
                uVar7 = FUN_140280b60(local_4b0);
                if (uVar7 != 0) {
                  puVar18[0x31] = uVar7;
                }
                pcVar15 = local_510 + 0x1a0;
                if (0xf < *(ulonglong *)(local_510 + 0x1b8)) {
                  pcVar15 = *(char **)pcVar15;
                }
                uVar11 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                         basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                   (local_490,pcVar15);
                uVar7 = FUN_140280b60(uVar11);
                if (uVar7 != 0) {
                  puVar18[0x32] = uVar7;
                }
                uVar7 = local_518;
                if (0x11 < (ulonglong)((longlong)local_508 - (longlong)local_510 >> 5)) {
                  pcVar15 = local_510 + 0x1e0;
                  if (0xf < *(ulonglong *)(local_510 + 0x1f8)) {
                    pcVar15 = *(char **)pcVar15;
                  }
                  iVar9 = FID_conflict_atoi(pcVar15);
                  *(short *)((longlong)puVar18 + 0xda) = (short)iVar9;
                  pcVar15 = local_510 + 0x220;
                  if (0xf < *(ulonglong *)(local_510 + 0x238)) {
                    pcVar15 = *(char **)pcVar15;
                  }
                  iVar9 = FID_conflict_atoi(pcVar15);
                  puVar18[0x37] = (uint)(float)iVar9;
                  uVar7 = local_518;
                }
              }
            }
          }
        }
LAB_14027853f:
        FUN_14000bc94(&local_510);
        local_518 = uVar7 + 1;
        puVar20 = (uint *)(ulonglong)local_518;
        param_3 = local_4e8;
      } while ((int)local_518 < (int)(local_4d0[1] - *local_4d0 >> 5));
    }
    FUN_1400999a8("Items loaded, calculating rarities...");
    DAT_14040b9f0 = DAT_14040b9f0 - ((int)DAT_14040b9ec + (int)DAT_14040b9f4);
    FUN_140279414(local_4d8);
    FUN_1400999a8("Checking for duplicate item recipes...");
    lVar14 = (plVar16[1] - *plVar16) +
             SUB168(SEXT816(-0x6c657a3bf6c657a3) * SEXT816(plVar16[1] - *plVar16),8);
    lVar17 = SUB168(SEXT816(-0x6c657a3bf6c657a3) * SEXT816(plVar16[1] - *plVar16),8) +
             (plVar16[1] - *plVar16);
    FUN_1400999a8("Loaded %d tile definitions.  Taking up around %d bytes of memory.",
                  (lVar17 >> 9) - (lVar17 >> 0x3f),((lVar14 >> 9) - (lVar14 >> 0x3f)) * 0x378);
    lVar14 = 1;
LAB_1402787fd:
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_450);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(param_3);
  }
  return lVar14;
}
