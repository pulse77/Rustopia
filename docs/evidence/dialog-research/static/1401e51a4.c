/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined1 FUN_1401e51a4(undefined8 param_1,undefined8 *param_2,int *param_3)

{
  undefined8 *puVar1;
  char cVar2;
  undefined1 uVar3;
  int iVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  longlong lVar9;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar10;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar11;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar12;
  longlong lVar13;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar14;
  int *piVar15;
  undefined4 *puVar16;
  undefined8 uVar17;
  undefined8 uVar18;
  undefined8 *puVar19;
  char *pcVar20;
  longlong *plVar21;
  undefined8 *puVar22;
  ulonglong uVar23;
  ulonglong uVar24;
  undefined8 *puVar25;
  size_t _Size;
  int iVar26;
  int iVar27;
  bool bVar28;
  bool bVar29;
  float fVar30;
  double dVar31;
  undefined1 auStack_668 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_648;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_640;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_638;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_630;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_628;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_620;
  undefined4 local_618;
  undefined1 local_608;
  float local_600;
  undefined4 local_5fc;
  undefined1 local_5f8;
  int local_5f4;
  undefined4 local_5f0;
  undefined4 local_5ec;
  undefined8 *local_5e8;
  undefined8 *local_5e0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_5d0;
  undefined8 local_5c8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_5c0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_5b8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_5b0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_5a8 [2];
  int *local_598;
  undefined1 local_590 [8];
  float local_588;
  undefined4 local_584;
  float local_578;
  undefined4 local_574;
  float local_568;
  undefined4 local_564;
  float local_558;
  undefined4 local_554;
  float local_548;
  undefined4 local_544;
  float local_538;
  undefined4 local_534;
  float local_528;
  undefined4 local_524;
  float local_518;
  undefined4 local_514;
  float local_508;
  undefined4 local_504;
  float local_4f8;
  undefined4 local_4f4;
  float local_4e8;
  undefined4 local_4e4;
  float local_4d8;
  undefined4 local_4d4;
  float local_4c8;
  undefined4 local_4c4;
  float local_4b8;
  undefined4 local_4b4;
  float local_4a8;
  undefined4 local_4a4;
  float local_498;
  undefined4 local_494;
  float local_488;
  undefined4 local_484;
  float local_478;
  undefined4 local_474;
  float local_468;
  undefined4 local_464;
  float local_458;
  undefined4 local_454;
  float local_448;
  undefined4 local_444;
  float local_438;
  undefined4 local_434;
  float local_428;
  undefined4 local_424;
  float local_418;
  undefined4 local_414;
  longlong local_408;
  longlong local_400;
  undefined8 local_3e8;
  undefined1 local_3e0 [72];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_398 [16];
  undefined8 local_388;
  undefined8 local_380;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_378 [16];
  undefined8 local_368;
  undefined8 local_360;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_358 [16];
  undefined8 local_348;
  undefined8 local_340;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_338 [16];
  undefined8 local_328;
  undefined8 local_320;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_318 [16];
  undefined8 local_308;
  undefined8 local_300;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_2f8 [16];
  undefined8 local_2e8;
  undefined8 local_2e0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_2d8 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_2b8;
  undefined7 uStack_2b7;
  undefined8 local_2a8;
  ulonglong local_2a0;
  undefined1 local_298;
  undefined7 uStack_297;
  undefined8 local_288;
  ulonglong local_280;
  undefined1 local_278;
  undefined7 uStack_277;
  undefined8 local_268;
  ulonglong local_260;
  undefined1 local_258 [432];
  ulonglong local_a8;
  
  local_3e8 = 0xfffffffffffffffe;
  local_a8 = DAT_1403fff60 ^ (ulonglong)auStack_668;
  if (DAT_14040b498 < 143.313) {
    DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
  }
  local_598 = param_3;
  FUN_14002f180(&local_600,param_1);
  local_600 = local_600 + -60.0;
  DAT_14040b494 = DAT_14040b494 + 1;
  local_5f0 = 0x40a00000;
  local_5ec = 0x40a00000;
  local_280 = 0xf;
  iVar27 = 0;
  local_288 = 0;
  local_298 = 0;
  FUN_140004e60(&local_298,"scroll_child",0xc);
  lVar9 = FUN_14001dc6c(param_1,&local_298);
  if (0xf < local_280) {
    FUN_140004184(CONCAT71(uStack_297,local_298),local_280 + 1,1);
  }
  local_280 = 0xf;
  local_288 = 0;
  local_298 = 0;
  DAT_14040b494 = DAT_14040b494 + 0x32;
  uVar3 = 1;
  local_608 = 1;
  if (0xf < (ulonglong)param_2[3]) {
    param_2 = (undefined8 *)*param_2;
  }
  FUN_140094c5c(&local_408,param_2);
  local_300 = 0xf;
  local_308 = 0;
  local_318[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_318,&DAT_140352ed4);
  local_2a0 = 0xf;
  local_2a8 = 0;
  local_2b8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Copy(&local_2b8,0x100,0);
  local_2a8 = 0;
  pbVar10 = &local_2b8;
  if (0xf < local_2a0) {
    pbVar10 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT71(uStack_2b7,local_2b8);
  }
  *pbVar10 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  iVar4 = 0;
  local_5f4 = 0;
  if (DAT_14040b498 < 100.351) {
    DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
  }
  local_5c8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              ((ulonglong)local_5c8._4_4_ << 0x20);
  iVar26 = iVar27;
  if (0 < (int)(local_400 - local_408 >> 5)) {
    do {
      DAT_14040b498 = DAT_14040b498 + 6.0;
      local_260 = 0xf;
      local_268 = 0;
      local_278 = 0;
      uVar24 = 1;
      FUN_140004e60(&local_278,&DAT_140352ee4,1);
      FUN_140096078(&local_408,&local_5e8,iVar27,&local_278);
      if (0xf < local_260) {
        FUN_140004184(CONCAT71(uStack_277,local_278),local_260 + 1,1);
      }
      puVar22 = local_5e0;
      puVar25 = local_5e8;
      local_260 = 0xf;
      local_268 = 0;
      local_278 = 0;
      if (local_5e8 == local_5e0) {
        FUN_14000bc94(&local_5e8);
        uVar3 = local_608;
        iVar4 = iVar26;
      }
      else {
        puVar19 = local_5e8;
        if (0xf < (ulonglong)local_5e8[3]) {
          puVar19 = (undefined8 *)*local_5e8;
        }
        _Size = 9;
        if ((ulonglong)local_5e8[2] < 9) {
          _Size = local_5e8[2];
        }
        if (((_Size == 0) || (iVar4 = memcmp(puVar19,"add_label",_Size), iVar4 == 0)) &&
           (puVar25[2] == 9)) {
          if (3 < (ulonglong)((longlong)puVar22 - (longlong)puVar25 >> 5)) {
            uVar18 = FUN_140057bcc(local_378,local_318,puVar25 + 8);
            pbVar10 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                      FUN_1400313b0(local_398,uVar18,&DAT_140352f44);
            puVar25 = local_5e8 + 4;
            local_588 = local_600;
            local_584 = local_5fc;
            uVar5 = FUN_1401ea004(local_5e8 + 0xc);
            uVar6 = FUN_1401e9fac(puVar25);
            local_630 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                        CONCAT44(local_630._4_4_,0xffffffff);
            local_638 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                        CONCAT44(local_638._4_4_,0xffffffff);
            local_640 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                        CONCAT44(local_640._4_4_,uVar5);
            local_648 = pbVar10;
            FUN_1401eb8d4(lVar9,&local_5f0,&local_588,uVar6);
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_378);
            DAT_14040b498 = DAT_14040b498 + 5.0;
            goto LAB_1401e819e;
          }
          DAT_14040b494 = DAT_14040b494 + 0x38;
          pcVar20 = "Error with add_label parms";
LAB_1401e5512:
          FUN_1400999a8(pcVar20);
        }
        else {
          cVar2 = FUN_1401b4fbc(puVar25,"add_label_with_icon");
          if (cVar2 != '\0') {
            if (4 < (ulonglong)((longlong)puVar22 - (longlong)puVar25 >> 5)) {
              local_5c8 = local_398;
              uVar18 = FUN_140057bcc(local_378,local_318,puVar25 + 8);
              pbVar10 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                        FUN_1400313b0(local_398,uVar18,&DAT_140352f6c);
              puVar25 = local_5e8 + 0xc;
              puVar22 = local_5e8 + 4;
              local_578 = local_600;
              local_574 = local_5fc;
              uVar5 = FUN_14008d5fc(local_5e8 + 0x10);
              uVar6 = FUN_1401ea004(puVar25);
              uVar7 = FUN_1401e9fac(puVar22);
              local_630 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                          CONCAT44(local_630._4_4_,0xffffffff);
              local_638 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                          CONCAT44(local_638._4_4_,uVar5);
              local_640 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                          CONCAT44(local_640._4_4_,uVar6);
              local_648 = pbVar10;
              FUN_1401eb8d4(lVar9,&local_5f0,&local_578,uVar7);
LAB_1401e56ab:
              pbVar10 = local_378;
              goto LAB_1401e56b2;
            }
            DAT_14040b494 = DAT_14040b494 + 0x4e;
            pcVar20 = "Error with add_label parms";
            goto LAB_1401e5512;
          }
          cVar2 = FUN_1401b4fbc(puVar25,"add_dual_layer_icon_label");
          if (cVar2 == '\0') {
            cVar2 = FUN_1401b4fbc(puVar25,"add_dual_layer_icon_label");
            if (cVar2 == '\0') {
              cVar2 = FUN_1401b4fbc(puVar25,"add_label_with_icon_button");
              if (cVar2 == '\0') {
                cVar2 = FUN_1401b4fbc(puVar25);
                if (cVar2 == '\0') {
                  cVar2 = FUN_1401b4fbc(puVar25,"add_label_with_ele_icon");
                  if (cVar2 == '\0') {
                    cVar2 = FUN_1401b4fbc(puVar25,"add_achieve");
                    if (cVar2 == '\0') {
                      cVar2 = FUN_1401b4fbc(puVar25,"add_achieve_button");
                      if (cVar2 == '\0') {
                        cVar2 = FUN_1401b4fbc(puVar25,"add_player_info");
                        if (cVar2 == '\0') {
                          cVar2 = FUN_1401b4fbc(puVar25,"add_fish_info");
                          if (cVar2 != '\0') {
                            if (4 < (ulonglong)((longlong)puVar22 - (longlong)puVar25 >> 5)) {
                              local_5d0 = local_398;
                              uVar18 = FUN_140057bcc(local_378,local_318,puVar25 + 4);
                              uVar18 = FUN_1400313b0(local_398,uVar18,&DAT_140353144);
                              puVar25 = local_5e8 + 0xc;
                              puVar22 = local_5e8 + 8;
                              local_4e8 = local_600;
                              local_4e4 = local_5fc;
                              uVar5 = FUN_14008d5fc(local_5e8 + 0x10);
                              uVar6 = FUN_14008d5fc(puVar25);
                              uVar7 = FUN_14008d5fc(puVar22);
                              local_638 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                           *)CONCAT44(local_638._4_4_,uVar5);
                              local_640 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                           *)CONCAT44(local_640._4_4_,uVar6);
                              local_648 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                           *)CONCAT44(local_648._4_4_,uVar7);
                              FUN_1401edc0c(lVar9,&local_5f0,&local_4e8,uVar18);
                              goto LAB_1401e56ab;
                            }
                            pcVar20 = "Error with add_achieve parms";
                            goto LAB_1401e5512;
                          }
                          cVar2 = FUN_1401b4fbc(puVar25,"add_textbox");
                          if (cVar2 == '\0') {
                            cVar2 = FUN_1401b4fbc(puVar25,"add_smalltext");
                            if (cVar2 == '\0') {
                              cVar2 = FUN_1401b4fbc(puVar25,"add_smalltext_forced");
                              if (cVar2 == '\0') {
                                cVar2 = FUN_1401b4fbc(puVar25,"add_smalltext_forced_alpha");
                                if (cVar2 == '\0') {
                                  cVar2 = FUN_1401b4fbc(puVar25,"add_player_picker");
                                  if (cVar2 == '\0') {
                                    cVar2 = FUN_1401b4fbc(puVar25,"add_item_picker");
                                    if (cVar2 == '\0') {
                                      cVar2 = FUN_1401b4fbc(puVar25,"add_confirm_item_picker");
                                      if (cVar2 == '\0') {
                                        cVar2 = FUN_1401b4fbc(puVar25,"text_scaling_string");
                                        if (cVar2 == '\0') {
                                          cVar2 = FUN_1401b4fbc(puVar25,"add_community_button");
                                          if (cVar2 != '\0') {
                                            if ((ulonglong)
                                                ((longlong)puVar22 - (longlong)puVar25 >> 5) < 4) {
                                              pcVar20 = "Error with add_button parms";
                                              goto LAB_1401e5512;
                                            }
                                            local_5d0 = local_358;
                                            local_5c0 = local_338;
                                            local_5b0 = local_398;
                                            local_5b8 = local_2f8;
                                            pbVar10 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_358,"");
                                            pbVar11 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_338,"");
                                            puVar25 = local_5e8;
                                            local_388 = 0;
                                            local_380 = 0;
                                            std::
                                            basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                            ::_Tidy(local_398,false,0);
                                            FUN_140004d38(local_398,puVar25 + 0xc,0,
                                                          0xffffffffffffffff);
                                            FUN_140057bcc(local_2d8,local_318,local_5e8 + 8);
                                            pbVar12 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)FUN_1400313b0(local_2f8);
                                            puVar25 = local_5e8;
                                            local_368 = 0;
                                            local_360 = 0;
                                            std::
                                            basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                            ::_Tidy(local_378,false,0);
                                            FUN_140004d38(local_378,puVar25 + 4,0,0xffffffffffffffff
                                                         );
                                            local_498 = local_600;
                                            local_494 = local_5fc;
                                            local_640 = local_398;
                                            local_648 = pbVar12;
                                            local_638 = pbVar11;
                                            local_630 = pbVar10;
                                            FUN_1401d3140(lVar9,&local_5f0,&local_498,local_378);
                                            pbVar10 = local_2d8;
                                            goto LAB_1401e56b2;
                                          }
                                          cVar2 = FUN_1401b4fbc(puVar25,"add_button");
                                          if (cVar2 == '\0') {
                                            cVar2 = FUN_1401b4fbc(puVar25,"add_small_font_button");
                                            if (cVar2 == '\0') {
                                              cVar2 = FUN_1401b4fbc(puVar25);
                                              if (cVar2 == '\0') {
                                                cVar2 = FUN_1401b4fbc(puVar25);
                                                if (cVar2 == '\0') {
                                                  cVar2 = FUN_1401b4fbc(puVar25);
                                                  if (cVar2 == '\0') {
                                                    cVar2 = FUN_1401b4fbc(puVar25);
                                                    if (cVar2 == '\0') {
                                                      cVar2 = FUN_1401b4fbc(puVar25,
                                                  "add_image_button");
                                                  if (cVar2 == '\0') {
                                                    cVar2 = FUN_1401b4fbc(puVar25,"add_checkicon");
                                                    if (cVar2 == '\0') {
                                                      cVar2 = FUN_1401b4fbc(puVar25,"add_checkbox");
                                                      if (cVar2 == '\0') {
                                                        cVar2 = FUN_1401b4fbc(puVar25,"dud_checkbox"
                                                                             );
                                                        if (cVar2 == '\0') {
                                                          cVar2 = FUN_1401b4fbc(puVar25,
                                                  "add_text_input");
                                                  if (cVar2 == '\0') {
                                                    cVar2 = FUN_1401b4fbc(puVar25,
                                                  "add_text_input_password");
                                                  if (cVar2 == '\0') {
                                                    cVar2 = FUN_1401b4fbc(puVar25,"embed_data");
                                                    if (cVar2 == '\0') {
                                                      cVar2 = FUN_1401b4fbc(puVar25,"end_dialog");
                                                      if (cVar2 == '\0') {
                                                        cVar2 = FUN_1401b4fbc(puVar25,"add_spacer");
                                                        if (cVar2 == '\0') {
                                                          cVar2 = FUN_1401b4fbc(puVar25,
                                                  "disable_resize");
                                                  if (cVar2 == '\0') {
                                                    cVar2 = FUN_1401b4fbc(puVar25,
                                                  "set_default_color");
                                                  if (cVar2 == '\0') {
                                                    cVar2 = FUN_1401b4fbc(puVar25,
                                                  "add_button_with_icon");
                                                  if (cVar2 != '\0') {
                                                    if (5 < (ulonglong)
                                                            ((longlong)puVar22 - (longlong)puVar25
                                                            >> 5)) {
                                                      DAT_14040b498 = DAT_14040b498 + 6.0;
                                                      local_5a8[0] = local_2d8;
                                                      local_5d0 = local_398;
                                                      local_5c0 = local_378;
                                                      local_5b0 = local_358;
                                                      pbVar10 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_2d8,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(puVar25 + 0x14));
                                                  pbVar11 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_398,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 0x10));
                                                  pbVar12 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_378,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 0xc));
                                                  uVar18 = FUN_140057bcc(local_2f8,local_318,
                                                                         local_5e8 + 8);
                                                  pbVar14 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)FUN_1400313b0(local_358,uVar18,&DAT_1403536dc);
                                                  uVar18 = std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_338,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 4));
                                                  local_418 = local_600;
                                                  local_414 = local_5fc;
                                                  local_620 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)((ulonglong)local_620 & 0xffffffffffffff00);
                                                  local_628 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)((ulonglong)local_628 & 0xffffffffffffff00);
                                                  local_648 = pbVar14;
                                                  local_640 = pbVar12;
                                                  local_638 = pbVar11;
                                                  local_630 = pbVar10;
                                                  FUN_1401f1018(lVar9,&local_5f0,&local_418,uVar18);
                                                  goto LAB_1401e6c5b;
                                                  }
                                                  pcVar20 = "Error with add_button_with_icon";
                                                  goto LAB_1401e5512;
                                                  }
                                                  cVar2 = FUN_1401b4fbc(puVar25,"max_checks");
                                                  if (cVar2 != '\0') {
                                                    DAT_14040b494 = DAT_14040b494 + 1;
                                                    std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_398,"max_checks");
                                                  pcVar20 = (char *)(local_5e8 + 4);
                                                  if (0xf < (ulonglong)local_5e8[7]) {
                                                    pcVar20 = *(char **)pcVar20;
                                                  }
                                                  puVar16 = (undefined4 *)
                                                            FUN_14006a64c(lVar9 + 0x88,local_398);
                                                  iVar4 = FID_conflict_atoi(pcVar20);
                                                  *puVar16 = 5;
                                                  puVar16[4] = iVar4;
                                                  if (*(longlong *)(puVar16 + 0x10) != 0) {
                                                    FUN_14000b018(*(longlong *)(puVar16 + 0x10),
                                                                  puVar16);
                                                  }
                                                  pbVar10 = local_398;
                                                  goto LAB_1401e63c9;
                                                  }
                                                  cVar2 = FUN_1401b4fbc(puVar25,"min_checks");
                                                  if (cVar2 == '\0') {
                                                    cVar2 = FUN_1401b4fbc(puVar25,"add_quick_exit");
                                                    if (cVar2 == '\0') {
                                                      cVar2 = FUN_1401b4fbc(puVar25,"set_labelXMult"
                                                                           );
                                                      if (cVar2 != '\0') {
                                                        plVar21 = puVar25 + 4;
                                                        if (0xf < (ulonglong)puVar25[7]) {
                                                          plVar21 = (longlong *)*plVar21;
                                                        }
                                                        dVar31 = (double)FUN_1402d8830(plVar21);
                                                        fVar30 = (float)dVar31;
                                                        if (fVar30 == 0.0) {
                                                          fVar30 = 1.5;
                                                        }
                                                        std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_398,"labelXMult");
                                                  piVar15 = (int *)FUN_14006a64c(lVar9 + 0x88,
                                                                                 local_398);
                                                  std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_398);
                                                  if (*piVar15 != 1) {
                                                    FUN_1401f3634(piVar15);
                                                  }
                                                  piVar15[4] = (int)fVar30;
                                                  goto LAB_1401e7da2;
                                                  }
                                                  }
                                                  else {
                                                    uVar18 = *(undefined8 *)
                                                              (*(longlong *)(lVar9 + 0x118) + 0x118)
                                                    ;
                                                    uVar17 = FUN_14002f180(local_590);
                                                    FUN_1401f27d8(uVar18,uVar17);
                                                  }
                                                  }
                                                  else {
                                                    DAT_14040b494 = DAT_14040b494 + 0x20;
                                                    std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_398,"min_checks");
                                                  pcVar20 = (char *)(local_5e8 + 4);
                                                  if (0xf < (ulonglong)local_5e8[7]) {
                                                    pcVar20 = *(char **)pcVar20;
                                                  }
                                                  puVar16 = (undefined4 *)
                                                            FUN_14006a64c(lVar9 + 0x88,local_398);
                                                  iVar4 = FID_conflict_atoi(pcVar20);
                                                  *puVar16 = 5;
                                                  puVar16[4] = iVar4;
                                                  if (*(longlong *)(puVar16 + 0x10) != 0) {
                                                    FUN_14000b018(*(longlong *)(puVar16 + 0x10),
                                                                  puVar16);
                                                  }
                                                  std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_398);
                                                  DAT_14040b498 = DAT_14040b498 + 115835.0;
                                                  }
                                                  }
                                                  else {
                                                    if (local_318 !=
                                                        (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)(puVar25 + 4)) {
                                                    FUN_140004d38(local_318,
                                                                  (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)(puVar25 + 4),0,0xffffffffffffffff);
                                                  }
                                                  DAT_14040b494 =
                                                       DAT_14040b494 -
                                                       ((int)DAT_14040b490 + (int)DAT_14040b498);
                                                  }
                                                  }
                                                  else {
                                                    local_608 = 0;
                                                  }
                                                  }
                                                  else {
                                                    uVar5 = FUN_1401e9fac(puVar25 + 4);
                                                    FUN_1401ea05c(&local_5f0,uVar5);
                                                  }
                                                  }
                                                  else {
                                                    if ((ulonglong)
                                                        ((longlong)puVar22 - (longlong)puVar25 >> 5)
                                                        < 4) {
                                                      FUN_1400999a8("Error with end_dialog parms");
                                                    }
                                                    else {
                                                      local_5a8[0] = local_2d8;
                                                      local_5d0 = local_398;
                                                      pbVar10 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_2d8,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(puVar25 + 0xc));
                                                  pbVar11 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_398,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 8));
                                                  uVar18 = std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_378,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 4));
                                                  local_648 = pbVar11;
                                                  local_640 = pbVar10;
                                                  FUN_1401f2a1c(lVar9,&local_5f0,local_5a8,uVar18);
                                                  DAT_14040b498 = DAT_14040b498 + 3.0;
                                                  }
                                                  std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_398,"labelXMult");
                                                  piVar15 = (int *)FUN_14006a64c(lVar9 + 0x88,
                                                                                 local_398);
                                                  std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_398);
                                                  DAT_14040b494 = DAT_14040b494 + 0x3a;
                                                  if (*piVar15 != 1) {
                                                    if (DAT_14040b498 < 133.796) {
                                                      DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
                                                    }
                                                    FUN_1401f3634(piVar15);
                                                  }
                                                  piVar15[4] = 0x3fc00000;
LAB_1401e7da2:
                                                  *piVar15 = 1;
                                                  if (*(longlong *)(piVar15 + 0x10) != 0) {
                                                    FUN_14000b018(*(longlong *)(piVar15 + 0x10),
                                                                  piVar15);
                                                  }
                                                  }
                                                  }
                                                  else {
                                                    uVar23 = (longlong)puVar22 - (longlong)puVar25
                                                             >> 5;
                                                    if ((1 < uVar23) && (1 < uVar23)) {
                                                      do {
                                                        FUN_1400149a8(&local_2b8,
                                                                      puVar25 + uVar24 * 4,0,
                                                                      0xffffffffffffffff);
                                                        FUN_140014ac4(&local_2b8,&DAT_14035363c);
                                                        DAT_14040b494 =
                                                             DAT_14040b494 -
                                                             ((int)DAT_14040b490 +
                                                             (int)DAT_14040b498);
                                                        uVar24 = (ulonglong)((int)uVar24 + 1);
                                                        puVar25 = local_5e8;
                                                      } while (uVar24 < (ulonglong)
                                                                        ((longlong)local_5e0 -
                                                                         (longlong)local_5e8 >> 5));
                                                    }
                                                    FUN_140014ac4(&local_2b8,&DAT_1403536cc,1);
                                                  }
                                                  }
                                                  else if ((ulonglong)
                                                           ((longlong)puVar22 - (longlong)puVar25 >>
                                                           5) < 5) {
                                                    FUN_1400999a8(
                                                  "Error with add_text_input_password parms");
                                                  DAT_14040b494 = DAT_14040b494 + 0x2a;
                                                  }
                                                  else {
                                                    local_5a8[0] = local_2d8;
                                                    local_5d0 = local_398;
                                                    pbVar10 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_2d8,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(puVar25 + 0xc));
                                                  uVar18 = FUN_140057bcc(local_358,local_318,
                                                                         local_5e8 + 8);
                                                  pbVar11 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)FUN_1400313b0(local_398,uVar18,&DAT_1403535dc);
                                                  uVar18 = std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_378,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 4));
                                                  pcVar20 = (char *)(local_5e8 + 0x10);
                                                  if (0xf < (ulonglong)local_5e8[0x13]) {
                                                    pcVar20 = *(char **)pcVar20;
                                                  }
                                                  local_428 = local_600;
                                                  local_424 = local_5fc;
                                                  iVar4 = FID_conflict_atoi(pcVar20);
                                                  local_638 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)CONCAT44(local_638._4_4_,iVar4);
                                                  local_648 = pbVar11;
                                                  local_640 = pbVar10;
                                                  uVar18 = FUN_1401e48cc(lVar9,&local_5f0,&local_428
                                                                         ,uVar18);
                                                  std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_358);
                                                  iVar26 = iVar26 + 1;
                                                  local_5f4 = iVar26;
                                                  if (iVar26 == 1) {
                                                    FUN_14002ffb4(uVar18);
                                                  }
                                                  }
                                                  }
                                                  else if ((ulonglong)
                                                           ((longlong)puVar22 - (longlong)puVar25 >>
                                                           5) < 5) {
                                                    FUN_1400999a8("Error with add_text_input parms")
                                                    ;
                                                    DAT_14040b498 = DAT_14040b498 + 9.0;
                                                  }
                                                  else {
                                                    DAT_14040b498 = DAT_14040b498 + 5.0;
                                                    local_5a8[0] = local_2d8;
                                                    local_5d0 = local_398;
                                                    pbVar10 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_2d8,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(puVar25 + 0xc));
                                                  uVar18 = FUN_140057bcc(local_358,local_318,
                                                                         local_5e8 + 8);
                                                  pbVar11 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)FUN_1400313b0(local_398,uVar18,&DAT_1403535cc);
                                                  uVar18 = std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_378,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 4));
                                                  pcVar20 = (char *)(local_5e8 + 0x10);
                                                  if (0xf < (ulonglong)local_5e8[0x13]) {
                                                    pcVar20 = *(char **)pcVar20;
                                                  }
                                                  local_438 = local_600;
                                                  local_434 = local_5fc;
                                                  iVar4 = FID_conflict_atoi(pcVar20);
                                                  local_638 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)CONCAT44(local_638._4_4_,iVar4);
                                                  local_648 = pbVar11;
                                                  local_640 = pbVar10;
                                                  uVar18 = FUN_1401ef618(lVar9,&local_5f0,&local_438
                                                                         ,uVar18);
                                                  std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_358);
                                                  iVar26 = iVar26 + 1;
                                                  local_5f4 = iVar26;
                                                  if (iVar26 == 1) {
                                                    FUN_14002ffb4(uVar18);
                                                    iVar4 = FUN_1402d3d58();
                                                    if (iVar4 % 100 == 0x47) {
                                                      DAT_14040b498 =
                                                           DAT_14040b498 + (float)(int)DAT_14040b490
                                                      ;
                                                    }
                                                  }
                                                  }
                                                  goto LAB_1401e819e;
                                                  }
                                                  if (2 < (ulonglong)
                                                          ((longlong)puVar22 - (longlong)puVar25 >>
                                                          5)) {
                                                    local_5a8[0] = local_2d8;
                                                    uVar18 = FUN_140057bcc(local_378,local_318,
                                                                           puVar25 + 8);
                                                    pbVar10 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)FUN_1400313b0(local_2d8,uVar18,&DAT_140353584);
                                                  uVar18 = std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_398,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 4));
                                                  uVar3 = FUN_1401f34a4(local_5e8 + 0xc,
                                                                        &DAT_140353544);
                                                  local_638 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)CONCAT71(local_638._1_7_,1);
                                                  local_640 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)CONCAT71(local_640._1_7_,uVar3);
                                                  local_648 = pbVar10;
                                                  FUN_1401f2570(lVar9,&local_5f0,local_5a8,uVar18);
                                                  goto LAB_1401e63c2;
                                                  }
                                                  pcVar20 = "Error with add_player_picker parms";
                                                  }
                                                  else {
                                                    if (2 < (ulonglong)
                                                            ((longlong)puVar22 - (longlong)puVar25
                                                            >> 5)) {
                                                      local_5a8[0] = local_2d8;
                                                      uVar18 = FUN_140057bcc(local_378,local_318,
                                                                             puVar25 + 8);
                                                      pbVar10 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)FUN_1400313b0(local_2d8,uVar18,&DAT_140353514);
                                                  uVar18 = std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_398,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 4));
                                                  uVar3 = FUN_1401f34a4(local_5e8 + 0xc,
                                                                        &DAT_1403534fc);
                                                  local_638 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)((ulonglong)local_638 & 0xffffffffffffff00);
                                                  local_640 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)CONCAT71(local_640._1_7_,uVar3);
                                                  local_648 = pbVar10;
                                                  FUN_1401f2570(lVar9,&local_5f0,local_5a8,uVar18);
                                                  std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_378);
                                                  bVar29 = DAT_14040b498 == 134.744;
                                                  bVar28 = 134.744 < DAT_14040b498;
                                                  goto LAB_1401e77fd;
                                                  }
                                                  pcVar20 = "Error with add_player_picker parms";
                                                  }
                                                  }
                                                  else {
                                                    if (6 < (ulonglong)
                                                            ((longlong)puVar22 - (longlong)puVar25
                                                            >> 5)) {
                                                      local_5d0 = local_2d8;
                                                      local_5c0 = local_398;
                                                      local_5b0 = local_378;
                                                      local_5b8 = local_358;
                                                      pbVar10 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_2d8,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(puVar25 + 0x14));
                                                  pbVar11 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_398,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 0x10));
                                                  pbVar12 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_378,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 0xc));
                                                  uVar18 = FUN_140057bcc(local_2f8,local_318,
                                                                         local_5e8 + 8);
                                                  pbVar14 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)FUN_1400313b0(local_358,uVar18,&DAT_1403534d4);
                                                  uVar18 = std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_338,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 4));
                                                  local_448 = local_600;
                                                  local_444 = local_5fc;
                                                  uVar3 = FUN_1401b4fbc(local_5e8 + 0x18,
                                                                        &DAT_14035348c);
                                                  local_620 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)CONCAT71(local_620._1_7_,uVar3);
                                                  local_628 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)CONCAT71(local_628._1_7_,1);
                                                  local_648 = pbVar14;
                                                  local_640 = pbVar12;
                                                  local_638 = pbVar11;
                                                  local_630 = pbVar10;
                                                  FUN_1401f1018(lVar9,&local_5f0,&local_448,uVar18);
                                                  std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_2f8);
                                                  iVar27 = (int)local_5c8;
                                                  iVar26 = local_5f4;
                                                  goto LAB_1401e819e;
                                                  }
                                                  pcVar20 = "Error with add_checkicon parms";
                                                  }
                                                  }
                                                  else {
                                                    if (5 < (ulonglong)
                                                            ((longlong)puVar22 - (longlong)puVar25
                                                            >> 5)) {
                                                      if ((puVar25[0x12] == 0) ||
                                                         (lVar13 = FUN_1400a6e18(),
                                                         puVar25 = local_5e8,
                                                         *(int *)(lVar13 + 0x1380) != 3)) {
                                                        DAT_14040b494 = DAT_14040b494 + 99;
                                                        local_5d0 = local_2d8;
                                                        local_5c0 = local_398;
                                                        local_5b0 = local_378;
                                                        local_5b8 = local_358;
                                                        pbVar10 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_2d8,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(puVar25 + 0x14));
                                                  pbVar11 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_398,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 0x10));
                                                  pbVar12 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_378,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 0xc));
                                                  pbVar14 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_358,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 8));
                                                  uVar18 = std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_338,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 4));
                                                  local_458 = local_600;
                                                  local_454 = local_5fc;
                                                  local_648 = pbVar14;
                                                  local_640 = pbVar12;
                                                  local_638 = pbVar11;
                                                  local_630 = pbVar10;
                                                  FUN_1401f2004(lVar9,&local_5f0,&local_458,uVar18);
                                                  iVar26 = local_5f4;
                                                  }
                                                  goto LAB_1401e819e;
                                                  }
                                                  pcVar20 = "Error with add_image_button parms";
                                                  }
                                                  }
                                                  else {
                                                    if ((puVar25[0x12] != 0) &&
                                                       (lVar13 = FUN_1400a6e18(),
                                                       puVar22 = local_5e0, puVar25 = local_5e8,
                                                       *(int *)(lVar13 + 0x1380) == 3))
                                                    goto LAB_1401e819e;
                                                    if (5 < (ulonglong)
                                                            ((longlong)puVar22 - (longlong)puVar25
                                                            >> 5)) {
                                                      local_5d0 = local_398;
                                                      local_5c0 = local_2d8;
                                                      local_5b0 = local_378;
                                                      local_5b8 = local_358;
                                                      local_388 = 0;
                                                      local_380 = 0;
                                                      std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::_Tidy(local_398,false,0);
                                                  FUN_140004d38(local_398,puVar25 + 0x14,0,
                                                                0xffffffffffffffff);
                                                  pbVar10 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_2d8,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 0x10));
                                                  pbVar11 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_378,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 0xc));
                                                  uVar18 = FUN_140057bcc(local_2f8,local_318,
                                                                         local_5e8 + 8);
                                                  pbVar12 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)FUN_1400313b0(local_358,uVar18,&DAT_140353464);
                                                  uVar18 = std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_338,
                                                             (
                                                  basic_string<char,struct_std::char_traits<char>,class_std::allocator<char>_>
                                                  *)(local_5e8 + 4));
                                                  local_630 = local_398;
                                                  local_648 = pbVar12;
                                                  local_640 = pbVar11;
                                                  local_638 = pbVar10;
                                                  FUN_1401f0658(lVar9,&local_5f0,local_5a8,uVar18);
                                                  goto LAB_1401e70bf;
                                                  }
                                                  pcVar20 = "Error with add_url_button parms";
                                                  }
                                                  }
                                                  else {
                                                    DAT_14040b498 = DAT_14040b498 + 39372.0;
                                                    if ((puVar25[0x12] != 0) &&
                                                       (lVar13 = FUN_1400a6e18(),
                                                       puVar22 = local_5e0, puVar25 = local_5e8,
                                                       *(int *)(lVar13 + 0x1380) == 3))
                                                    goto LAB_1401e819e;
                                                    if (DAT_14040b498 < 90.458) {
                                                      DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
                                                    }
                                                    if (5 < (ulonglong)
                                                            ((longlong)puVar22 - (longlong)puVar25
                                                            >> 5)) {
                                                      DAT_14040b494 = DAT_14040b494 + 1;
                                                      local_5d0 = local_398;
                                                      local_5c0 = local_378;
                                                      local_5b0 = local_358;
                                                      local_5b8 = local_2d8;
                                                      local_388 = 0;
                                                      local_380 = 0;
                                                      std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::_Tidy(local_398,false,0);
                                                  FUN_140004d38(local_398,puVar25 + 0x14,0,
                                                                0xffffffffffffffff);
                                                  puVar25 = local_5e8;
                                                  local_368 = 0;
                                                  local_360 = 0;
                                                  std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::_Tidy(local_378,false,0);
                                                  FUN_140004d38(local_378,puVar25 + 0x10,0,
                                                                0xffffffffffffffff);
                                                  puVar25 = local_5e8;
                                                  local_348 = 0;
                                                  local_340 = 0;
                                                  std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::_Tidy(local_358,false,0);
                                                  FUN_140004d38(local_358,puVar25 + 0xc,0,
                                                                0xffffffffffffffff);
                                                  FUN_140057bcc(local_2f8,local_318,local_5e8 + 8);
                                                  pbVar10 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)FUN_1400313b0(local_2d8);
                                                  puVar25 = local_5e8;
                                                  local_328 = 0;
                                                  local_320 = 0;
                                                  std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::_Tidy(local_338,false,0);
                                                  FUN_140004d38(local_338,puVar25 + 4,0,
                                                                0xffffffffffffffff);
                                                  local_468 = local_600;
                                                  local_464 = local_5fc;
                                                  local_630 = local_398;
                                                  local_638 = local_378;
                                                  local_640 = local_358;
                                                  local_648 = pbVar10;
                                                  FUN_1401db0e8(lVar9,&local_5f0,&local_468,
                                                                local_338);
                                                  goto LAB_1401e70bf;
                                                  }
                                                  pcVar20 = 
                                                  "Error with add_cmmnty_toprated_bttn parms";
                                                  }
                                                }
                                                else {
                                                  if ((puVar25[0x12] != 0) &&
                                                     (lVar13 = FUN_1400a6e18(), puVar22 = local_5e0,
                                                     puVar25 = local_5e8,
                                                     *(int *)(lVar13 + 0x1380) == 3))
                                                  goto LAB_1401e819e;
                                                  if (5 < (ulonglong)
                                                          ((longlong)puVar22 - (longlong)puVar25 >>
                                                          5)) {
                                                    local_5d0 = local_398;
                                                    local_5c0 = local_378;
                                                    local_5b0 = local_358;
                                                    local_5b8 = local_2d8;
                                                    local_388 = 0;
                                                    local_380 = 0;
                                                    std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::_Tidy(local_398,false,0);
                                                  FUN_140004d38(local_398,puVar25 + 0x14,0,
                                                                0xffffffffffffffff);
                                                  puVar25 = local_5e8;
                                                  local_368 = 0;
                                                  local_360 = 0;
                                                  std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::_Tidy(local_378,false,0);
                                                  FUN_140004d38(local_378,puVar25 + 0x10,0,
                                                                0xffffffffffffffff);
                                                  puVar25 = local_5e8;
                                                  local_348 = 0;
                                                  local_340 = 0;
                                                  std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::_Tidy(local_358,false,0);
                                                  FUN_140004d38(local_358,puVar25 + 0xc,0,
                                                                0xffffffffffffffff);
                                                  FUN_140057bcc(local_2f8,local_318,local_5e8 + 8);
                                                  pbVar10 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)FUN_1400313b0(local_2d8);
                                                  puVar25 = local_5e8;
                                                  local_328 = 0;
                                                  local_320 = 0;
                                                  std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::_Tidy(local_338,false,0);
                                                  FUN_140004d38(local_338,puVar25 + 4,0,
                                                                0xffffffffffffffff);
                                                  local_478 = local_600;
                                                  local_474 = local_5fc;
                                                  local_630 = local_398;
                                                  local_638 = local_378;
                                                  local_640 = local_358;
                                                  local_648 = pbVar10;
                                                  FUN_1401da640(lVar9,&local_5f0,&local_478,
                                                                local_338);
LAB_1401e70bf:
                                                  pbVar10 = local_2f8;
                                                  goto LAB_1401e63c9;
                                                  }
                                                  pcVar20 = 
                                                  "Error with add_cmmnty_toptotal_bttn parms";
                                                }
                                                goto LAB_1401e5512;
                                              }
                                              if ((puVar25[0x12] == 0) ||
                                                 (lVar13 = FUN_1400a6e18(), puVar22 = local_5e0,
                                                 puVar25 = local_5e8, *(int *)(lVar13 + 0x1380) != 3
                                                 )) {
                                                DAT_14040b494 =
                                                     DAT_14040b494 -
                                                     ((int)DAT_14040b490 + (int)DAT_14040b498);
                                                if ((ulonglong)
                                                    ((longlong)puVar22 - (longlong)puVar25 >> 5) < 6
                                                   ) {
                                                  pcVar20 = 
                                                  "Error with add_cmmnty_toptoday_bttn parms";
                                                  goto LAB_1401e5512;
                                                }
                                                local_5d0 = local_398;
                                                local_5c0 = local_378;
                                                local_5b0 = local_358;
                                                local_5b8 = local_2d8;
                                                local_388 = 0;
                                                local_380 = 0;
                                                std::
                                                basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                ::_Tidy(local_398,false,0);
                                                FUN_140004d38(local_398,puVar25 + 0x14,0,
                                                              0xffffffffffffffff);
                                                puVar25 = local_5e8;
                                                local_368 = 0;
                                                local_360 = 0;
                                                std::
                                                basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                ::_Tidy(local_378,false,0);
                                                FUN_140004d38(local_378,puVar25 + 0x10,0,
                                                              0xffffffffffffffff);
                                                puVar25 = local_5e8;
                                                local_348 = 0;
                                                local_340 = 0;
                                                std::
                                                basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                ::_Tidy(local_358,false,0);
                                                FUN_140004d38(local_358,puVar25 + 0xc,0,
                                                              0xffffffffffffffff);
                                                FUN_140057bcc(local_2f8,local_318,local_5e8 + 8);
                                                pbVar10 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)FUN_1400313b0(local_2d8);
                                                puVar25 = local_5e8;
                                                local_328 = 0;
                                                local_320 = 0;
                                                std::
                                                basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                ::_Tidy(local_338,false,0);
                                                FUN_140004d38(local_338,puVar25 + 4,0,
                                                              0xffffffffffffffff);
                                                local_488 = local_600;
                                                local_484 = local_5fc;
                                                local_630 = local_398;
                                                local_638 = local_378;
                                                local_640 = local_358;
                                                local_648 = pbVar10;
                                                FUN_1401d9b50(lVar9,&local_5f0,&local_488,local_338)
                                                ;
                                                std::
                                                basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                ::
                                                ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                          (local_2f8);
                                                DAT_14040b498 = DAT_14040b498 + 3.0;
                                              }
                                            }
                                            else {
                                              if ((ulonglong)
                                                  ((longlong)puVar22 - (longlong)puVar25 >> 5) < 4)
                                              {
                                                DAT_14040b494 = DAT_14040b494 + 0x3d;
                                                pcVar20 = "Error with add_small_font_button parms";
                                                goto LAB_1401e5512;
                                              }
                                              local_5d0 = local_2d8;
                                              local_5c0 = local_358;
                                              local_5b0 = local_398;
                                              local_5b8 = local_338;
                                              pbVar10 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_2d8,"");
                                              pbVar11 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_358,"");
                                              puVar25 = local_5e8;
                                              local_388 = 0;
                                              local_380 = 0;
                                              std::
                                              basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                              ::_Tidy(local_398,false,0);
                                              FUN_140004d38(local_398,puVar25 + 0xc,0,
                                                            0xffffffffffffffff);
                                              FUN_140057bcc(local_2f8,local_318,local_5e8 + 8);
                                              pbVar12 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)FUN_1400313b0(local_338);
                                              puVar25 = local_5e8;
                                              local_368 = 0;
                                              local_360 = 0;
                                              std::
                                              basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                              ::_Tidy(local_378,false,0);
                                              FUN_140004d38(local_378,puVar25 + 4,0,
                                                            0xffffffffffffffff);
                                              local_640 = local_398;
                                              local_648 = pbVar12;
                                              local_638 = pbVar11;
                                              local_630 = pbVar10;
                                              FUN_1401f0b20(lVar9,&local_5f0,local_5a8,local_378);
LAB_1401e6c5b:
                                              std::
                                              basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                              ::
                                              ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                        (local_2f8);
                                              DAT_14040b494 =
                                                   DAT_14040b494 -
                                                   ((int)DAT_14040b490 + (int)DAT_14040b498);
                                              iVar26 = local_5f4;
                                            }
                                          }
                                          else {
                                            if (3 < (ulonglong)
                                                    ((longlong)puVar22 - (longlong)puVar25 >> 5)) {
                                              local_5d0 = local_2d8;
                                              local_5c0 = local_358;
                                              local_5b0 = local_398;
                                              local_5b8 = local_338;
                                              pbVar10 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_2d8,"");
                                              pbVar11 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)std::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  ::
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                            (local_358,"");
                                              puVar25 = local_5e8;
                                              local_388 = 0;
                                              local_380 = 0;
                                              std::
                                              basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                              ::_Tidy(local_398,false,0);
                                              FUN_140004d38(local_398,puVar25 + 0xc,0,
                                                            0xffffffffffffffff);
                                              FUN_140057bcc(local_2f8,local_318,local_5e8 + 8);
                                              pbVar12 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)FUN_1400313b0(local_338);
                                              puVar25 = local_5e8;
                                              local_368 = 0;
                                              local_360 = 0;
                                              std::
                                              basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                              ::_Tidy(local_378,false,0);
                                              FUN_140004d38(local_378,puVar25 + 4,0,
                                                            0xffffffffffffffff);
                                              local_640 = local_398;
                                              local_648 = pbVar12;
                                              local_638 = pbVar11;
                                              local_630 = pbVar10;
                                              FUN_1401f0658(lVar9,&local_5f0,local_5a8,local_378);
                                              pbVar10 = local_2f8;
                                              goto LAB_1401e56b2;
                                            }
                                            DAT_14040b498 = DAT_14040b498 + 3.0;
                                            FUN_1400999a8("Error with add_button parms");
                                            DAT_14040b498 = DAT_14040b498 + 2.0;
                                          }
                                        }
                                        else {
                                          if ((ulonglong)
                                              ((longlong)puVar22 - (longlong)puVar25 >> 5) < 2) {
                                            pcVar20 = "Error with text_scaling_string";
                                            goto LAB_1401e5512;
                                          }
                                          if (puVar25 + 4 != &DAT_1403fe7d8) {
                                            FUN_140004d38(&DAT_1403fe7d8,puVar25 + 4,0,
                                                          0xffffffffffffffff);
                                          }
                                        }
                                      }
                                      else {
                                        if ((ulonglong)((longlong)puVar22 - (longlong)puVar25 >> 5)
                                            < 5) {
                                          pcVar20 = "Error with add_confirm_item_picker parms";
                                          goto LAB_1401e5512;
                                        }
                                        uVar18 = FUN_140057bcc(local_378,local_318,puVar25 + 8);
                                        uVar18 = FUN_1400313b0(local_398,uVar18,&DAT_14035322c);
                                        local_640 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)(local_5e8 + 0x10);
                                        local_648 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)(local_5e8 + 0xc);
                                        FUN_1401f0544(lVar9,&local_5f0,local_5e8 + 4,uVar18);
                                        std::
                                        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                        ::
                                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  (local_398);
                                        std::
                                        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                        ::
                                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  (local_378);
                                        DAT_14040b498 = DAT_14040b498 + 0.0;
                                      }
                                      goto LAB_1401e819e;
                                    }
                                    if (3 < (ulonglong)((longlong)puVar22 - (longlong)puVar25 >> 5))
                                    {
                                      uVar18 = FUN_140057bcc(local_378,local_318,puVar25 + 8);
                                      uVar18 = FUN_1400313b0(local_398,uVar18,&DAT_1403531f4);
                                      local_648 = (
                                                  basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                  *)(local_5e8 + 0xc);
                                      FUN_1401f0464(lVar9,&local_5f0,local_5e8 + 4,uVar18);
                                      std::
                                      basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                      ::
                                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                (local_398);
                                      goto LAB_1401e63c2;
                                    }
                                    pcVar20 = "Error with add_item_picker parms";
                                  }
                                  else {
                                    if (2 < (ulonglong)((longlong)puVar22 - (longlong)puVar25 >> 5))
                                    {
                                      local_5d0 = local_378;
                                      FUN_140057bcc(local_358,local_318,puVar25 + 8);
                                      pbVar10 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                 *)FUN_1400313b0(local_378);
                                      puVar25 = local_5e8;
                                      local_388 = 0;
                                      local_380 = 0;
                                      std::
                                      basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                      ::_Tidy(local_398,false,0);
                                      FUN_140004d38(local_398,puVar25 + 4,0,0xffffffffffffffff);
                                      local_648 = pbVar10;
                                      FUN_1401efe78(lVar9,&local_5f0,local_5a8,local_398);
                                      pbVar10 = local_358;
                                      goto LAB_1401e63c9;
                                    }
                                    pcVar20 = "Error with add_player_picker parms";
                                  }
                                }
                                else {
                                  if (3 < (ulonglong)((longlong)puVar22 - (longlong)puVar25 >> 5)) {
                                    local_5d0 = local_398;
                                    uVar18 = FUN_140057bcc(local_378,local_318,puVar25 + 4);
                                    uVar18 = FUN_1400313b0(local_398,uVar18,&DAT_1403531d4);
                                    puVar25 = local_5e8 + 0xc;
                                    local_4a8 = local_600;
                                    local_4a4 = local_5fc;
                                    uVar6 = FUN_14008d614(local_5e8 + 8);
                                    uVar5 = FUN_1401ea004(puVar25);
                                    local_640 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                 *)CONCAT44(local_640._4_4_,uVar6);
                                    local_648 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                                 *)CONCAT44(local_648._4_4_,uVar5);
                                    FUN_1401ef1b4(lVar9,&local_5f0,&local_4a8,uVar18);
                                    goto LAB_1401e63c2;
                                  }
                                  pcVar20 = "Error with add_textbox parms";
                                }
                              }
                              else {
                                DAT_14040b494 = DAT_14040b494 + 0x61;
                                if (2 < (ulonglong)((longlong)puVar22 - (longlong)puVar25 >> 5)) {
                                  uVar18 = FUN_140057bcc(local_378,local_318,puVar25 + 4);
                                  uVar18 = FUN_1400313b0(local_398,uVar18,&DAT_1403531b4);
                                  local_4b8 = local_600;
                                  local_4b4 = local_5fc;
                                  uVar5 = FUN_1401ea004(local_5e8 + 8);
                                  local_648 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                               *)CONCAT44(local_648._4_4_,uVar5);
                                  FUN_1401eed10(lVar9,&local_5f0,&local_4b8,uVar18);
                                  goto LAB_1401e63c2;
                                }
                                pcVar20 = "Error with add_textbox parms";
                              }
                            }
                            else {
                              if (2 < (ulonglong)((longlong)puVar22 - (longlong)puVar25 >> 5)) {
                                uVar18 = FUN_140057bcc(local_378,local_318,puVar25 + 4);
                                uVar18 = FUN_1400313b0(local_398,uVar18,&DAT_14035318c);
                                local_4c8 = local_600;
                                local_4c4 = local_5fc;
                                uVar5 = FUN_1401ea004(local_5e8 + 8);
                                local_648 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                             *)CONCAT44(local_648._4_4_,uVar5);
                                FUN_1401eea00(lVar9,&local_5f0,&local_4c8,uVar18);
LAB_1401e63c2:
                                pbVar10 = local_378;
LAB_1401e63c9:
                                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ::~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                          (pbVar10);
                                goto LAB_1401e819e;
                              }
                              pcVar20 = "Error with add_textbox parms";
                            }
                            goto LAB_1401e5512;
                          }
                          if ((ulonglong)((longlong)puVar22 - (longlong)puVar25 >> 5) < 3) {
                            FUN_1400999a8("Error with add_textbox parms");
                            bVar29 = DAT_14040b498 == 169.428;
                            bVar28 = 169.428 < DAT_14040b498;
LAB_1401e77fd:
                            if (!bVar28 && !bVar29) {
                              DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
                            }
                          }
                          else {
                            uVar18 = FUN_140057bcc(local_378,local_318,puVar25 + 4);
                            uVar18 = FUN_1400313b0(local_398,uVar18,&DAT_140353164);
                            local_4d8 = local_600;
                            local_4d4 = local_5fc;
                            uVar5 = FUN_1401ea004(local_5e8 + 8);
                            local_648 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                         *)CONCAT44(local_648._4_4_,uVar5);
                            FUN_1401ee728(lVar9,&local_5f0,&local_4d8,uVar18);
                            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                      (local_378);
                            DAT_14040b494 = DAT_14040b494 + 1;
                          }
                        }
                        else if ((ulonglong)((longlong)puVar22 - (longlong)puVar25 >> 5) < 5) {
                          DAT_14040b498 = DAT_14040b498 + -17251.4;
                          FUN_1400999a8("Error with add_achieve parms");
                          DAT_14040b494 = DAT_14040b494 + 0x31;
                        }
                        else {
                          if (DAT_14040b498 < 111.332) {
                            DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
                          }
                          local_5d0 = local_398;
                          uVar18 = FUN_140057bcc(local_378,local_318,puVar25 + 4);
                          uVar18 = FUN_1400313b0(local_398,uVar18,&DAT_14035311c);
                          puVar25 = local_5e8 + 0xc;
                          puVar22 = local_5e8 + 8;
                          local_4f8 = local_600;
                          local_4f4 = local_5fc;
                          uVar5 = FUN_14008d5fc(local_5e8 + 0x10);
                          uVar6 = FUN_14008d5fc(puVar25);
                          uVar7 = FUN_14008d5fc(puVar22);
                          local_638 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                       *)CONCAT44(local_638._4_4_,uVar5);
                          local_640 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                       *)CONCAT44(local_640._4_4_,uVar6);
                          local_648 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                       *)CONCAT44(local_648._4_4_,uVar7);
                          FUN_1401ed0c4(lVar9,&local_5f0,&local_4f8,uVar18);
                          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                    (local_378);
                          DAT_14040b494 = DAT_14040b494 + 1;
                          iVar26 = local_5f4;
                        }
                        goto LAB_1401e819e;
                      }
                      if (4 < (ulonglong)((longlong)puVar22 - (longlong)puVar25 >> 5)) {
                        local_5d0 = local_398;
                        local_5c0 = local_378;
                        uVar18 = FUN_140057bcc(local_338,local_318,puVar25 + 8);
                        pbVar10 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *
                                  )FUN_1400313b0(local_398,uVar18,&DAT_1403530dc);
                        uVar18 = FUN_140057bcc(local_358,local_318,local_5e8 + 4);
                        uVar18 = FUN_1400313b0(local_378,uVar18,&DAT_140353104);
                        puVar25 = local_5e8 + 0xc;
                        local_508 = local_600;
                        local_504 = local_5fc;
                        uVar5 = FUN_14008d5fc(local_5e8 + 0x10);
                        uVar6 = FUN_1401ea004(puVar25);
                        local_630 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                     *)CONCAT71(local_630._1_7_,1);
                        local_638 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                     *)CONCAT44(local_638._4_4_,uVar5);
                        local_640 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                     *)CONCAT44(local_640._4_4_,uVar6);
                        local_648 = pbVar10;
                        FUN_1401ec864(lVar9,&local_5f0,&local_508,uVar18);
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_358);
                        goto LAB_1401e5f2c;
                      }
                      pcVar20 = "Error with add_achieve_button parms";
                    }
                    else {
                      if (4 < (ulonglong)((longlong)puVar22 - (longlong)puVar25 >> 5)) {
                        local_5d0 = local_398;
                        local_5c0 = local_378;
                        uVar18 = FUN_140057bcc(local_338,local_318,puVar25 + 8);
                        pbVar10 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *
                                  )FUN_1400313b0(local_398,uVar18,&DAT_140353084);
                        uVar18 = FUN_140057bcc(local_358,local_318,local_5e8 + 4);
                        uVar18 = FUN_1400313b0(local_378,uVar18,&DAT_1403530a4);
                        puVar25 = local_5e8 + 0xc;
                        local_518 = local_600;
                        local_514 = local_5fc;
                        uVar5 = FUN_14008d5fc(local_5e8 + 0x10);
                        uVar6 = FUN_1401ea004(puVar25);
                        local_630 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                     *)((ulonglong)local_630 & 0xffffffffffffff00);
                        local_638 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                     *)CONCAT44(local_638._4_4_,uVar5);
                        local_640 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                     *)CONCAT44(local_640._4_4_,uVar6);
                        local_648 = pbVar10;
                        FUN_1401ec864(lVar9,&local_5f0,&local_518,uVar18);
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_358);
LAB_1401e5f2c:
                        pbVar10 = local_338;
LAB_1401e56b2:
                        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(pbVar10);
                        iVar26 = local_5f4;
                        goto LAB_1401e819e;
                      }
                      pcVar20 = "Error with add_achieve parms";
                    }
                  }
                  else {
                    if (5 < (ulonglong)((longlong)puVar22 - (longlong)puVar25 >> 5)) {
                      local_5d0 = local_398;
                      uVar18 = FUN_140057bcc(local_378,local_318,puVar25 + 8);
                      pbVar10 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                FUN_1400313b0(local_398,uVar18,&DAT_140353034);
                      puVar19 = local_5e8 + 0x10;
                      puVar25 = local_5e8 + 0xc;
                      puVar22 = local_5e8 + 4;
                      local_528 = local_600;
                      local_524 = local_5fc;
                      uVar5 = FUN_14008d5fc(local_5e8 + 0x14);
                      uVar6 = FUN_14008d5fc(puVar19);
                      uVar7 = FUN_1401ea004(puVar25);
                      uVar8 = FUN_1401e9fac(puVar22);
                      local_630 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *
                                  )CONCAT44(local_630._4_4_,uVar5);
                      local_638 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *
                                  )CONCAT44(local_638._4_4_,uVar6);
                      local_640 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *
                                  )CONCAT44(local_640._4_4_,uVar7);
                      local_648 = pbVar10;
                      FUN_1401eb8d4(lVar9,&local_5f0,&local_528,uVar8);
                      goto LAB_1401e5997;
                    }
                    pcVar20 = "Error with add_label parms";
                  }
                }
                else {
                  DAT_14040b498 = DAT_14040b498 + 0.0;
                  if (6 < (ulonglong)((longlong)puVar22 - (longlong)puVar25 >> 5)) {
                    DAT_14040b494 = DAT_14040b494 + 1;
                    local_5b8 = local_2f8;
                    local_5c8 = local_338;
                    local_5b0 = local_358;
                    local_5c0 = local_378;
                    local_2e8 = 0;
                    local_2e0 = 0;
                    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                              (local_2f8,false,0);
                    FUN_140004d38(local_2f8,puVar25 + 0x18,0,0xffffffffffffffff);
                    puVar25 = local_5e8;
                    local_328 = 0;
                    local_320 = 0;
                    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                              (local_338,false,0);
                    FUN_140004d38(local_338,puVar25 + 0x14,0,0xffffffffffffffff);
                    puVar25 = local_5e8;
                    local_348 = 0;
                    local_340 = 0;
                    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                              (local_358,false,0);
                    FUN_140004d38(local_358,puVar25 + 0x10,0,0xffffffffffffffff);
                    puVar25 = local_5e8;
                    local_368 = 0;
                    local_360 = 0;
                    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                              (local_378,false,0);
                    FUN_140004d38(local_378,puVar25 + 8,0,0xffffffffffffffff);
                    local_388 = 0;
                    local_380 = 0;
                    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                              (local_398,false,0);
                    FUN_140004d38(local_398,local_318,0,0xffffffffffffffff);
                    puVar25 = local_5e8 + 4;
                    local_538 = local_600;
                    local_534 = local_5fc;
                    uVar5 = FUN_1401ea004(local_5e8 + 0xc);
                    uVar6 = FUN_1401e9fac(puVar25);
                    local_620 = local_2f8;
                    local_628 = local_338;
                    local_630 = local_358;
                    local_638 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                CONCAT44(local_638._4_4_,uVar5);
                    local_640 = local_378;
                    local_648 = local_398;
                    FUN_1401ead3c(lVar9,&local_5f0,&local_538,uVar6);
                    goto LAB_1401e819e;
                  }
                  pcVar20 = "Error with add_label_with_icon_button_list parms";
                }
                goto LAB_1401e5512;
              }
              if (5 < (ulonglong)((longlong)puVar22 - (longlong)puVar25 >> 5)) {
                DAT_14040b498 = DAT_14040b498 + 4.0;
                local_5b8 = local_2f8;
                local_5c8 = local_398;
                local_2e0 = 0xf;
                local_2e8 = 0;
                local_2f8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
                FUN_140004d38(local_2f8,puVar25 + 0x14,0,0xffffffffffffffff);
                uVar18 = FUN_140057bcc(local_378,local_318,local_5e8 + 8);
                pbVar10 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                          FUN_1400313b0(local_398,uVar18,&DAT_14035301c);
                puVar25 = local_5e8 + 0xc;
                puVar22 = local_5e8 + 4;
                local_548 = local_600;
                local_544 = local_5fc;
                uVar5 = FUN_14008d5fc(local_5e8 + 0x10);
                uVar6 = FUN_1401ea004(puVar25);
                uVar7 = FUN_1401e9fac(puVar22);
                local_628 = local_2f8;
                local_630 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                            CONCAT44(local_630._4_4_,0xffffffff);
                local_638 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                            CONCAT44(local_638._4_4_,uVar5);
                local_640 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                            CONCAT44(local_640._4_4_,uVar6);
                local_648 = pbVar10;
                FUN_1401ea484(lVar9,&local_5f0,&local_548,uVar7);
                goto LAB_1401e56ab;
              }
              FUN_1400999a8("Error with add_label parms");
              DAT_14040b494 = DAT_14040b494 + 0x46;
            }
            else {
              if ((ulonglong)((longlong)puVar22 - (longlong)puVar25 >> 5) < 8) {
                DAT_14040b494 = DAT_14040b494 + 0x26;
                pcVar20 = "Error with add_label parms";
                goto LAB_1401e5512;
              }
              fVar30 = (float)FUN_14008d614(puVar25 + 0x1c);
              local_5f8 = fVar30 != 0.0;
              local_5b8 = local_398;
              uVar18 = FUN_140057bcc(local_378,local_318,local_5e8 + 8);
              pbVar10 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                        FUN_1400313b0(local_398,uVar18,&DAT_140352ffc);
              puVar19 = local_5e8 + 0x14;
              puVar1 = local_5e8 + 0x10;
              puVar25 = local_5e8 + 0xc;
              puVar22 = local_5e8 + 4;
              local_558 = local_600;
              local_554 = local_5fc;
              iVar27 = FUN_14008d5fc(local_5e8 + 0x18);
              uVar5 = FUN_14008d5fc(puVar19);
              uVar6 = FUN_14008d5fc(puVar1);
              uVar7 = FUN_1401ea004(puVar25);
              uVar8 = FUN_1401e9fac(puVar22);
              local_618 = 0xffffffff;
              local_620 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                          CONCAT71(local_620._1_7_,local_5f8);
              local_628 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                          CONCAT44(local_628._4_4_,(float)iVar27);
              local_630 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                          CONCAT44(local_630._4_4_,uVar5);
              local_638 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                          CONCAT44(local_638._4_4_,uVar6);
              local_640 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                          CONCAT44(local_640._4_4_,uVar7);
              local_648 = pbVar10;
              FUN_1401ebf9c(lVar9,&local_5f0,&local_558,uVar8);
LAB_1401e5997:
              std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
              ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_378);
              iVar27 = (int)local_5c8;
              iVar26 = local_5f4;
            }
          }
          else {
            iVar4 = DAT_14040b494 - ((int)DAT_14040b498 + (int)DAT_14040b490);
            if ((ulonglong)((longlong)puVar22 - (longlong)puVar25 >> 5) < 8) {
              DAT_14040b494 = iVar4 + 0x35;
              pcVar20 = "Error with add_label parms";
              goto LAB_1401e5512;
            }
            DAT_14040b494 = iVar4 - ((int)DAT_14040b498 + (int)DAT_14040b490);
            fVar30 = (float)FUN_14008d614(puVar25 + 0x1c);
            local_5f8 = fVar30 != 0.0;
            local_5b8 = local_398;
            uVar18 = FUN_140057bcc(local_378,local_318,local_5e8 + 8);
            pbVar10 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                      FUN_1400313b0(local_398,uVar18,&DAT_140352fc4);
            puVar19 = local_5e8 + 0x14;
            puVar1 = local_5e8 + 0x10;
            puVar25 = local_5e8 + 0xc;
            puVar22 = local_5e8 + 4;
            local_568 = local_600;
            local_564 = local_5fc;
            iVar27 = FUN_14008d5fc(local_5e8 + 0x18);
            uVar5 = FUN_14008d5fc(puVar19);
            uVar6 = FUN_14008d5fc(puVar1);
            uVar7 = FUN_1401ea004(puVar25);
            uVar8 = FUN_1401e9fac(puVar22);
            local_618 = 0xffffffff;
            local_620 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                        CONCAT71(local_620._1_7_,local_5f8);
            local_628 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                        CONCAT44(local_628._4_4_,(float)iVar27);
            local_630 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                        CONCAT44(local_630._4_4_,uVar5);
            local_638 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                        CONCAT44(local_638._4_4_,uVar6);
            local_640 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                        CONCAT44(local_640._4_4_,uVar7);
            local_648 = pbVar10;
            FUN_1401ebf9c(lVar9,&local_5f0,&local_568,uVar8);
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_378);
            iVar27 = (int)local_5c8;
            iVar26 = local_5f4;
            if (DAT_14040b498 < 144.819) {
              DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
            }
          }
        }
LAB_1401e819e:
        uVar3 = local_608;
        FUN_14000bc94(&local_5e8);
        iVar4 = iVar26;
      }
      iVar27 = iVar27 + 1;
      local_5c8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                  CONCAT44(local_5c8._4_4_,iVar27);
      iVar26 = iVar4;
    } while (iVar27 < (int)(local_400 - local_408 >> 5));
  }
  *local_598 = iVar4;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_398,"embed_data");
  uVar18 = FUN_14006a64c(lVar9 + 0x88,local_398);
  FUN_1400985f0(uVar18,&local_2b8);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_398);
  uVar18 = FUN_140050a98(local_3e0,*(undefined8 *)(lVar9 + 0x118));
  FUN_14000a524(local_258,uVar18);
  FUN_14002c1b4(local_258);
  DAT_14040b498 = DAT_14040b498 + 2.0;
  FUN_14000a8f0(local_258);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_2b8);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_318);
  FUN_140094d14(&local_408);
  return uVar3;
}
