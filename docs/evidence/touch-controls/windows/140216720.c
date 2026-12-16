void FUN_140216720(longlong param_1,char param_2)
{
  float fVar1;
  char cVar2;
  undefined1 uVar3;
  int iVar4;
  undefined8 uVar5;
  longlong lVar6;
  int *piVar7;
  undefined4 *puVar8;
  undefined8 uVar9;
  undefined8 uVar10;
  undefined8 uVar11;
  ulonglong uVar12;
  undefined4 uVar13;
  undefined4 uVar14;
  float fVar15;
  float fVar16;
  float fVar17;
  undefined4 uVar18;
  undefined1 auStack_4a8 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_488;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_480;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_478;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_470;
  undefined1 local_468;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_458;
  undefined4 local_450;
  undefined4 local_44c;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_448;
  undefined4 local_440 [2];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_438;
  undefined4 local_430 [2];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_428 [16];
  undefined8 local_418;
  undefined8 local_410;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_408 [16];
  undefined8 local_3f8;
  undefined8 local_3f0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_3e8 [32];
  undefined8 local_3c8;
  undefined8 local_3c0 [2];
  undefined8 local_3b0;
  ulonglong local_3a8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_3a0 [2];
  undefined8 local_390;
  ulonglong local_388;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_380 [16];
  undefined8 local_370;
  undefined8 local_368;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_360 [16];
  undefined8 local_350;
  undefined8 local_348;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_340 [56];
  undefined1 local_308 [72];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_2c0 [16];
  undefined8 local_2b0;
  undefined8 local_2a8;
  undefined1 local_2a0 [56];
  undefined1 local_268 [432];
  ulonglong local_b8;
  local_3c8 = 0xfffffffffffffffe;
  local_b8 = DAT_1403fff60 ^ (ulonglong)auStack_4a8;
  if (DAT_14040b600 < 100.564) {
    DAT_14040b5fc = DAT_14040b5fc - DAT_14040b5f8;
  }
  FUN_14001e188();
  uVar13 = FUN_140090fa8();
  uVar14 = FUN_140090fa8();
  FUN_140090fa8();
  fVar15 = (float)FUN_140090fd4();
  local_440[0] = 0;
  local_458 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3a0;
  local_388 = 0xf;
  local_390 = 0;
  local_3a0[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                 ((ulonglong)local_3a0[0] & 0xffffffffffffff00);
  FUN_140004e60(local_3a0,"Options",7);
  local_410 = 0xf;
  local_418 = 0;
  local_428[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_428,"title",5);
  local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3a0;
  uVar5 = FUN_140020ff8(param_1,local_428,uVar14,0);
  FUN_14002a7c4(uVar5,1,0);
  lVar6 = FUN_14002f180(&local_458,uVar5);
  fVar17 = *(float *)(lVar6 + 4) + 0.0;
  uVar18 = 0x41100000;
  DAT_14040b600 = DAT_14040b600 + 2.0;
  cVar2 = FUN_1400a15f4();
  if (cVar2 != '\0') {
    if (DAT_14040b600 < 155.137) {
      DAT_14040b5fc = DAT_14040b5fc - DAT_14040b5f8;
    }
    uVar18 = 0x41300000;
  }
  FUN_1400302f0(local_440,local_430,uVar18);
  local_2a8 = 0xf;
  local_2b0 = 0;
  local_2c0[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  uVar5 = FUN_1400a164c(local_3c0);
  FID_conflict_operator_(local_2c0,uVar5);
  if (0xf < local_3a8) {
    FUN_140004184(local_3c0[0],local_3a8 + 1,1);
  }
  local_458 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0;
  uVar5 = FUN_14001fda8(local_3c0,"UbiServices Profile ID: ",local_2c0);
  local_410 = 0xf;
  local_418 = 0;
  local_428[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_428,"DNA ID",6);
  local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)uVar5;
  FUN_140020ff8(param_1,local_428,uVar14,fVar17);
  fVar17 = fVar17 + fVar15;
  DAT_14040b600 = DAT_14040b600 + 7.0;
  local_458 = local_428;
  local_410 = 0xf;
  local_418 = 0;
  local_428[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_428,"Personal Settings",0x11);
  local_3f0 = 0xf;
  local_3f8 = 0;
  local_408[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_408,"Parental",8);
  local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              ((ulonglong)local_480 & 0xffffffffffffff00);
  local_488 = local_428;
  lVar6 = FUN_140021288(param_1,local_408,uVar14,fVar17);
  local_458 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_140211e7c;
  FUN_14003132c(local_340,&local_458);
  local_388 = 0xf;
  local_390 = 0;
  local_3a0[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                 ((ulonglong)local_3a0[0] & 0xffffffffffffff00);
  FUN_140004e60(local_3a0,"OnButtonSelected",0x10);
  uVar5 = FUN_14006a564(lVar6 + 0x88,local_3a0);
  FUN_14003175c(uVar5,local_3c0,local_340,0);
  FUN_140082dac(local_3c0);
  if (0xf < local_388) {
    FUN_140004184(local_3a0[0],local_388 + 1,1);
  }
  local_388 = 0xf;
  local_390 = 0;
  local_3a0[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                 ((ulonglong)local_3a0[0] & 0xffffffffffffff00);
  FUN_140012d98(local_340);
  DAT_14040b5fc = DAT_14040b5fc - ((int)DAT_14040b5f8 + (int)DAT_14040b600);
  FUN_1400300c8(lVar6,0x96);
  FUN_14002a7c4(lVar6,local_440[0],local_430[0]);
  DAT_14040b5fc = DAT_14040b5fc + 0x10;
  FUN_14002e994(lVar6);
  FUN_14002ac50(lVar6,0);
  DAT_14040b600 = DAT_14040b600 + 2.0;
  uVar18 = FUN_1400910dc();
  local_478._0_4_ = local_440[0];
  local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_480._4_4_,local_430[0]);
  local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT71(local_488._1_7_,1);
  FUN_14021eea0(lVar6,0xfbe3a5ff,0xfbe3a5ff,uVar18);
  lVar6 = FUN_14002f180(&local_458,lVar6);
  fVar17 = fVar17 + *(float *)(lVar6 + 4) + fVar15;
  lVar6 = FUN_1400a6e18();
  if (*(int *)(lVar6 + 0x1380) != 3) {
    lVar6 = FUN_1400a6e18();
    if ((0xc < *(int *)(lVar6 + 0x1384)) && (param_2 != '\0')) {
      local_458 = local_408;
      local_3f0 = 0xf;
      local_3f8 = 0;
      local_408[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(local_408,"Privacy Settings",0x10);
      local_410 = 0xf;
      local_418 = 0;
      local_428[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(local_428,"privacysettings",0xf);
      local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                  ((ulonglong)local_480 & 0xffffffffffffff00);
      local_488 = local_408;
      lVar6 = FUN_140021288(param_1,local_428,uVar14,fVar17);
      FUN_14002a7c4(lVar6,local_440[0],local_430[0]);
      uVar14 = FUN_1400910dc();
      local_478._0_4_ = local_440[0];
      local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                  CONCAT44(local_480._4_4_,local_430[0]);
      local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                  CONCAT71(local_488._1_7_,1);
      FUN_14021eea0(lVar6,0xfbe3a5ff,0xfbe3a5ff,uVar14);
      FUN_1400300c8(lVar6,0x96);
      DAT_14040b600 = DAT_14040b600 + 5.0;
      local_458 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_140211e7c;
      FUN_14003132c(local_340,&local_458);
      local_388 = 0xf;
      local_390 = 0;
      local_3a0[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                     ((ulonglong)local_3a0[0] & 0xffffffffffffff00);
      FUN_140004e60(local_3a0,"OnButtonSelected",0x10);
      uVar5 = FUN_14006a564(lVar6 + 0x88,local_3a0);
      FUN_14003175c(uVar5,local_3c0,local_340,0);
      FUN_140082dac(local_3c0);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3a0);
      FUN_140012d98(local_340);
      DAT_14040b5fc = DAT_14040b5fc + 0x3c;
      FUN_14002a7c4(lVar6,local_440[0],local_430[0]);
      DAT_14040b600 = DAT_14040b600 + 8.0;
      lVar6 = FUN_14002f180(&local_458,lVar6);
      fVar17 = fVar17 + *(float *)(lVar6 + 4) + fVar15 * 2.0;
      DAT_14040b5fc = DAT_14040b5fc - ((int)DAT_14040b5f8 + (int)DAT_14040b600);
      goto LAB_140216d7c;
    }
  }
  fVar17 = fVar17 + fVar15;
LAB_140216d7c:
  local_458 = local_408;
  local_448 = local_428;
  local_438 = local_360;
  local_3a0[0] = local_380;
  local_3f0 = 0xf;
  local_3f8 = 0;
  local_408[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_408,&DAT_1403596c4,3);
  local_410 = 0xf;
  local_418 = 0;
  local_428[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_428,"SFX volume",10);
  local_348 = 0xf;
  local_350 = 0;
  local_360[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_360);
  local_370 = 0;
  local_368 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_380,false,0);
  FUN_140004e60(local_380);
  uVar14 = FUN_140090fa8();
  local_470 = local_408;
  local_478 = local_428;
  local_480 = local_360;
  local_488 = local_380;
  lVar6 = FUN_14002dcac(param_1,uVar13,fVar17,uVar14);
  local_3b0 = 0;
  local_3a8 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0,false,0);
  FUN_140004e60(local_3c0);
  local_390 = 0;
  local_388 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3a0,false,0);
  FUN_140004e60(local_3a0,"progress");
  uVar5 = FUN_1400a6e18();
  piVar7 = (int *)FUN_1400a4594(uVar5,local_3c0);
  if (*piVar7 == 0) {
    *piVar7 = 1;
    piVar7[4] = 0;
    if (*(longlong *)(piVar7 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar7 + 0x10),piVar7);
    }
  }
  puVar8 = (undefined4 *)FUN_14006a64c(lVar6 + 0x48,local_3a0);
  iVar4 = piVar7[4];
  *puVar8 = 1;
  puVar8[4] = iVar4;
  if (*(longlong *)(puVar8 + 0x10) != 0) {
    FUN_14000b018(*(longlong *)(puVar8 + 0x10),puVar8);
  }
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3a0);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0);
  DAT_14040b5fc = DAT_14040b5fc - ((int)DAT_14040b5f8 + (int)DAT_14040b600);
  local_458 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_140214220;
  FUN_140205d5c(local_340);
  local_3b0 = 0;
  local_3a8 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0,false,0);
  FUN_140004e60(local_3c0,"progress",8);
  uVar5 = FUN_14006a64c(lVar6 + 0x48,local_3c0);
  uVar5 = FUN_140098474(uVar5);
  FUN_140019a5c(uVar5,local_3a0,local_340,0);
  FUN_140082dac(local_3a0);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0);
  FUN_140012d10(local_340);
  fVar17 = fVar15 + fVar17 + fVar15;
  local_3a0[0] = local_360;
  local_438 = local_408;
  local_458 = local_428;
  local_448 = local_3e8;
  uVar5 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_360,"Max");
  uVar9 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_408,"Music volume");
  uVar10 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
           basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_428,"Min");
  uVar11 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
           basic_string<char,std::char_traits<char>,std::allocator<char>_>
                     (local_3e8,"interface/slider_button.rttex");
  uVar14 = FUN_140090fa8();
  local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)uVar11;
  local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)uVar10;
  local_478 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)uVar9;
  local_470 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)uVar5;
  lVar6 = FUN_14002dcac(param_1,uVar13,fVar17,uVar14);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_380,"music_vol");
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0,"progress"
            );
  uVar5 = FUN_1400a6e18();
  piVar7 = (int *)FUN_1400a4594(uVar5,local_380);
  if (*piVar7 == 0) {
    *piVar7 = 1;
    piVar7[4] = 0;
    if (*(longlong *)(piVar7 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar7 + 0x10),piVar7);
    }
  }
  puVar8 = (undefined4 *)FUN_14006a64c(lVar6 + 0x48,local_3c0);
  iVar4 = piVar7[4];
  *puVar8 = 1;
  puVar8[4] = iVar4;
  if (*(longlong *)(puVar8 + 0x10) != 0) {
    FUN_14000b018(*(longlong *)(puVar8 + 0x10),puVar8);
  }
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_380);
  local_458 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_140214110;
  FUN_140205d5c(local_340,&local_458);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0,"progress"
            );
  uVar5 = FUN_14006a64c(lVar6 + 0x48,local_3c0);
  uVar5 = FUN_140098474(uVar5);
  FUN_140019a5c(uVar5,local_380,local_340,0);
  FUN_140082dac(local_380);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0);
  FUN_140012d10(local_340);
  DAT_14040b5fc = DAT_14040b5fc - ((int)DAT_14040b5f8 + (int)DAT_14040b600);
  fVar16 = (float)FUN_1400911f0();
  fVar17 = fVar16 + fVar15 + fVar15 + fVar17;
  local_3a0[0] = local_3e8;
  local_438 = local_360;
  local_458 = local_408;
  local_448 = local_428;
  uVar5 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_3e8,"Max");
  uVar12 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
           basic_string<char,std::char_traits<char>,std::allocator<char>_>
                     (local_360,"Graphic Detail");
  uVar9 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_408,"Min");
  uVar10 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
           basic_string<char,std::char_traits<char>,std::allocator<char>_>
                     (local_428,"interface/slider_button.rttex");
  uVar14 = FUN_140090fa8();
  local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)uVar10;
  local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)uVar9;
  local_478 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)uVar12;
  local_470 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)uVar5;
  lVar6 = FUN_14002dcac(param_1,uVar13,fVar17,uVar14);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_380,"graphic_detail");
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0,"progress"
            );
  uVar5 = FUN_1400a6e18();
  piVar7 = (int *)FUN_1400a4594(uVar5,local_380);
  if (*piVar7 == 0) {
    *piVar7 = 1;
    piVar7[4] = 0;
    if (*(longlong *)(piVar7 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar7 + 0x10),piVar7);
    }
  }
  puVar8 = (undefined4 *)FUN_14006a64c(lVar6 + 0x48,local_3c0);
  iVar4 = piVar7[4];
  *puVar8 = 1;
  puVar8[4] = iVar4;
  if (*(longlong *)(puVar8 + 0x10) != 0) {
    FUN_14000b018(*(longlong *)(puVar8 + 0x10),puVar8);
  }
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_380);
  local_458 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_140214310;
  FUN_140205d5c(local_340,&local_458);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0,"progress"
            );
  uVar5 = FUN_14006a64c(lVar6 + 0x48,local_3c0);
  uVar5 = FUN_140098474(uVar5);
  FUN_140019a5c(uVar5,local_380,local_340,0);
  FUN_140082dac(local_380);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0);
  FUN_140012d10(local_340);
  fVar17 = fVar17 + fVar15;
  local_3a0[0] = local_3e8;
  local_438 = local_380;
  uVar5 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    (local_3e8,"Fullscreen mode");
  uVar9 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    (local_380,"check_fullscreen");
  uVar10 = FUN_1400a6e18();
  uVar3 = FUN_140007774(uVar10);
  local_468 = 0;
  local_470._0_4_ = 0x3f800000;
  local_478 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              ((ulonglong)local_478 & 0xffffffff00000000);
  local_480._0_1_ = uVar3;
  local_488._0_4_ = fVar17;
  lVar6 = FUN_140022b38(param_1,uVar9,uVar5,uVar13);
  local_458 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_140211e7c;
  FUN_14003132c(local_340,&local_458);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0,
             "OnButtonSelected");
  uVar5 = FUN_14006a564(lVar6 + 0x88,local_3c0);
  FUN_14003175c(uVar5,local_360,local_340,0);
  FUN_140082dac(local_360);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0);
  FUN_140012d98(local_340);
  lVar6 = FUN_14002a3c4(local_3a0,lVar6,0,1);
  fVar17 = ((*(float *)(lVar6 + 0xc) - *(float *)(lVar6 + 4)) - 0.0) + fVar17 + fVar15;
  local_3a0[0] = local_3e8;
  local_438 = local_380;
  uVar5 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    (local_3e8,"Use spacebar for punch");
  uVar9 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    (local_380,"check_use_spacebar_for_punch");
  uVar10 = FUN_1400a6e18();
  uVar3 = FUN_140007790(uVar10);
  local_468 = 0;
  local_470 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_470._4_4_,0x3f800000);
  local_478 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              ((ulonglong)local_478 & 0xffffffff00000000);
  local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT71(local_480._1_7_,uVar3);
  local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_488._4_4_,fVar17);
  lVar6 = FUN_140022b38(param_1,uVar9,uVar5,uVar13);
  local_458 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_140211e7c;
  FUN_14003132c(local_340,&local_458);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0,
             "OnButtonSelected");
  uVar5 = FUN_14006a564(lVar6 + 0x88,local_3c0);
  FUN_14003175c(uVar5,local_360,local_340,0);
  FUN_140082dac(local_360);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0);
  FUN_140012d98(local_340);
  lVar6 = FUN_14002a3c4(local_3a0,lVar6,0,1);
  fVar17 = ((*(float *)(lVar6 + 0xc) - *(float *)(lVar6 + 4)) - 0.0) + fVar17 + fVar15;
  cVar2 = FUN_1400a15f4();
  if (cVar2 != '\0') {
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    basic_string<char,std::char_traits<char>,std::allocator<char>_>
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0,"touch")
    ;
    local_3a0[0] = local_3e8;
    local_438 = local_360;
    uVar5 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>
                      (local_3e8,"Enable touch controls");
    uVar9 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_360,"check_touch")
    ;
    uVar10 = FUN_1400a6e18();
    piVar7 = (int *)FUN_1400a4594(uVar10,local_3c0);
    if (*piVar7 == 0) {
      *piVar7 = 5;
      piVar7[4] = 0;
      if (*(longlong *)(piVar7 + 0x10) != 0) {
        FUN_14000b018(*(longlong *)(piVar7 + 0x10),piVar7);
      }
    }
    local_468 = 0;
    local_470 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT44(local_470._4_4_,0x3f800000);
    local_478 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                ((ulonglong)local_478 & 0xffffffff00000000);
    local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT71(local_480._1_7_,piVar7[4] != 0);
    local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT44(local_488._4_4_,fVar17);
    lVar6 = FUN_140022b38(param_1,uVar9,uVar5,uVar13);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0);
    DAT_14040b5fc = DAT_14040b5fc + 1;
    local_458 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_140211e7c;
    FUN_14003132c(local_340,&local_458);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_380,"OnButtonSelected");
    uVar5 = FUN_14006a564(lVar6 + 0x88,local_380);
    FUN_14003175c(uVar5,local_408,local_340,0);
    FUN_140082dac(local_408);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_380);
    FUN_140012d98(local_340);
    DAT_14040b5fc = DAT_14040b5fc - ((int)DAT_14040b5f8 + (int)DAT_14040b600);
    lVar6 = FUN_14002a3c4(local_3a0,lVar6,0,1);
    fVar17 = ((*(float *)(lVar6 + 0xc) - *(float *)(lVar6 + 4)) - 0.0) + fVar17 + fVar15;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    basic_string<char,std::char_traits<char>,std::allocator<char>_>
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0,"enter")
    ;
    local_3a0[0] = local_3e8;
    local_438 = local_360;
    uVar5 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>
                      (local_3e8,"Allow <ENTER> to default to yes in menus (dangerous!)");
    uVar9 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_360,"check_enter")
    ;
    uVar10 = FUN_1400a6e18();
    piVar7 = (int *)FUN_1400a4594(uVar10,local_3c0);
    if (*piVar7 == 0) {
      *piVar7 = 5;
      piVar7[4] = 0;
      if (*(longlong *)(piVar7 + 0x10) != 0) {
        FUN_14000b018(*(longlong *)(piVar7 + 0x10),piVar7);
      }
    }
    local_468 = 0;
    local_470 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT44(local_470._4_4_,0x3f800000);
    local_478 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                ((ulonglong)local_478 & 0xffffffff00000000);
    local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT71(local_480._1_7_,piVar7[4] != 0);
    local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT44(local_488._4_4_,fVar17);
    lVar6 = FUN_140022b38(param_1,uVar9,uVar5,uVar13);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0);
    local_458 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_140211e7c;
    FUN_14003132c(local_340,&local_458);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_380,"OnButtonSelected");
    uVar5 = FUN_14006a564(lVar6 + 0x88,local_380);
    FUN_14003175c(uVar5,local_408,local_340,0);
    FUN_140082dac(local_408);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_380);
    FUN_140012d98(local_340);
    lVar6 = FUN_14002a3c4(local_3a0,lVar6,0,1);
    fVar17 = ((*(float *)(lVar6 + 0xc) - *(float *)(lVar6 + 4)) - 0.0) + fVar17 + fVar15;
    DAT_14040b5fc = DAT_14040b5fc + 1;
  }
  iVar4 = FUN_140078ae0();
  if (iVar4 != 2) {
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    basic_string<char,std::char_traits<char>,std::allocator<char>_>
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0,
               "addJump");
    local_3a0[0] = local_3e8;
    local_438 = local_360;
    uVar5 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>
                      (local_3e8,"Add jump button to the left too");
    uVar9 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>
                      (local_360,"check_addJump");
    uVar10 = FUN_1400a6e18();
    piVar7 = (int *)FUN_1400a4594(uVar10,local_3c0);
    if (*piVar7 == 0) {
      *piVar7 = 5;
      piVar7[4] = 0;
      if (*(longlong *)(piVar7 + 0x10) != 0) {
        FUN_14000b018(*(longlong *)(piVar7 + 0x10),piVar7);
      }
    }
    local_468 = 0;
    local_470 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT44(local_470._4_4_,0x3f800000);
    local_478 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                ((ulonglong)local_478 & 0xffffffff00000000);
    local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT71(local_480._1_7_,piVar7[4] != 0);
    local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT44(local_488._4_4_,fVar17);
    lVar6 = FUN_140022b38(param_1,uVar9,uVar5,uVar13);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0);
    local_458 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_140211e7c;
    FUN_14003132c(local_340,&local_458);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_380,"OnButtonSelected");
    uVar5 = FUN_14006a564(lVar6 + 0x88,local_380);
    FUN_14003175c(uVar5,local_408,local_340,0);
    FUN_140082dac(local_408);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_380);
    FUN_140012d98(local_340);
    lVar6 = FUN_14002a3c4(local_3a0,lVar6,0,1);
    DAT_14040b5fc = DAT_14040b5fc + 0x35;
    fVar17 = ((*(float *)(lVar6 + 0xc) - *(float *)(lVar6 + 4)) - 0.0) + fVar17 + fVar15;
    iVar4 = FUN_1402d3d58();
    if (iVar4 == (iVar4 / 100) * 100) {
      DAT_14040b600 = DAT_14040b600 + (float)(int)DAT_14040b5f8;
    }
  }
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0,
             "rememberZoom");
  local_3a0[0] = local_3e8;
  local_438 = local_408;
  uVar5 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    (local_3e8,"Remember Zoom Through Doors");
  uVar9 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    (local_408,"check_rememberZoom");
  uVar10 = FUN_1400a6e18();
  piVar7 = (int *)FUN_1400a4594(uVar10,local_3c0);
  if (*piVar7 == 0) {
    *piVar7 = 5;
    piVar7[4] = 0;
    if (*(longlong *)(piVar7 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar7 + 0x10),piVar7);
    }
  }
  local_468 = 0;
  local_470 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_470._4_4_,0x3f800000);
  local_478 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              ((ulonglong)local_478 & 0xffffffff00000000);
  local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_488._4_4_,fVar17);
  local_480._0_1_ = piVar7[4] != 0;
  lVar6 = FUN_140022b38(param_1,uVar9,uVar5,uVar13);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0);
  local_458 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_140211e7c;
  FUN_14003132c(local_2a0,&local_458);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_380,"OnButtonSelected");
  uVar5 = FUN_14006a564(lVar6 + 0x88,local_380);
  FUN_14003175c(uVar5,local_428,local_2a0,0);
  FUN_140082dac(local_428);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_380);
  FUN_140012d98(local_2a0);
  DAT_14040b5fc = DAT_14040b5fc + 0x28;
  lVar6 = FUN_14002a3c4(local_3a0,lVar6,0,1);
  fVar16 = ((*(float *)(lVar6 + 0xc) - *(float *)(lVar6 + 4)) - 0.0) + fVar17 + fVar15;
  fVar17 = (float)FUN_140090fd4();
  FUN_1400302f0(&local_44c,&local_450,0x41a00000);
  DAT_14040b5fc = DAT_14040b5fc - ((int)DAT_14040b5f8 + (int)DAT_14040b600);
  local_458 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_458._4_4_,0x40a00000);
  FUN_140090fa8();
  uVar14 = FUN_1400910b0();
  DAT_14040b600 = DAT_14040b600 + 14015.6;
  local_3a0[0] = local_340;
  local_438 = local_3e8;
  uVar5 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_340,"Support Page");
  uVar9 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_3e8,"support");
  uVar18 = FUN_140090fa8();
  local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              ((ulonglong)local_480._1_7_ << 8);
  local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)uVar5;
  lVar6 = FUN_140021288(param_1,uVar9,uVar18,fVar16);
  FUN_14002a7c4(lVar6,local_44c,local_450);
  local_478 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_478._4_4_,local_44c);
  local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_480._4_4_,local_450);
  local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT71(local_488._1_7_,1);
  FUN_14021eea0(lVar6,0xccb887ff,0xccb887ff,uVar14);
  FUN_1400300c8(lVar6,0x96);
  local_448 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_140211e7c;
  FUN_14003132c(local_308,&local_448);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0,
             "OnButtonSelected");
  uVar5 = FUN_14006a564(lVar6 + 0x88,local_3c0);
  FUN_14003175c(uVar5,local_380,local_308,0);
  FUN_140082dac(local_380);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0);
  FUN_140012d98(local_308);
  DAT_14040b600 = DAT_14040b600 + 104632.0;
  FUN_14002a7c4(lVar6,local_44c,local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_360,"size2d");
  piVar7 = (int *)FUN_14006a64c(lVar6 + 0x88,local_360);
  if (*piVar7 == 0) {
    *piVar7 = 3;
    piVar7[4] = 0;
    piVar7[5] = 0;
    if (*(longlong *)(piVar7 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar7 + 0x10),piVar7);
    }
  }
  fVar1 = (float)piVar7[5];
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_360);
  fVar16 = fVar16 + fVar1 + fVar17;
  DAT_14040b5fc = DAT_14040b5fc + 1;
  local_3a0[0] = local_340;
  local_438 = local_3e8;
  uVar5 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    (local_340,"Privacy Policy");
  uVar9 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_3e8,"privacy");
  uVar18 = FUN_140090fa8();
  local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              ((ulonglong)local_480 & 0xffffffffffffff00);
  local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)uVar5;
  lVar6 = FUN_140021288(param_1,uVar9,uVar18,fVar16);
  if (DAT_14040b600 < 29.0338) {
    DAT_14040b5fc = DAT_14040b5fc - DAT_14040b5f8;
  }
  FUN_14002a7c4(lVar6,local_44c,local_450);
  local_478 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_478._4_4_,local_44c);
  local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_480._4_4_,local_450);
  local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT71(local_488._1_7_,1);
  FUN_14021eea0(lVar6,0xccb887ff,0xccb887ff,uVar14);
  DAT_14040b5fc = DAT_14040b5fc - ((int)DAT_14040b5f8 + (int)DAT_14040b600);
  FUN_1400300c8(lVar6,0x96);
  DAT_14040b600 = DAT_14040b600 + 8.0;
  local_448 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_140211e7c;
  FUN_14003132c(local_308,&local_448);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0,
             "OnButtonSelected");
  uVar5 = FUN_14006a564(lVar6 + 0x88,local_3c0);
  FUN_14003175c(uVar5,local_360,local_308,0);
  FUN_140082dac(local_360);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0);
  FUN_140012d98(local_308);
  FUN_14002a7c4(lVar6,local_44c,local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_380,"size2d");
  piVar7 = (int *)FUN_14006a64c(lVar6 + 0x88,local_380);
  if (*piVar7 == 0) {
    *piVar7 = 3;
    piVar7[4] = 0;
    piVar7[5] = 0;
    if (*(longlong *)(piVar7 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar7 + 0x10),piVar7);
    }
  }
  fVar1 = (float)piVar7[5];
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_380);
  fVar16 = fVar16 + fVar1 + fVar17;
  local_3a0[0] = local_340;
  local_438 = local_3e8;
  uVar5 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_340,"Terms of Use");
  uVar9 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_3e8,"terms");
  uVar18 = FUN_140090fa8();
  local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              ((ulonglong)local_480 & 0xffffffffffffff00);
  local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)uVar5;
  lVar6 = FUN_140021288(param_1,uVar9,uVar18,fVar16);
  FUN_14002a7c4(lVar6,local_44c,local_450);
  local_478 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_478._4_4_,local_44c);
  local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_480._4_4_,local_450);
  local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT71(local_488._1_7_,1);
  FUN_14021eea0(lVar6,0xccb887ff,0xccb887ff,uVar14);
  FUN_1400300c8(lVar6,0x96);
  DAT_14040b600 = DAT_14040b600 + 5.0;
  local_448 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_140211e7c;
  FUN_14003132c(local_308,&local_448);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0,
             "OnButtonSelected");
  uVar5 = FUN_14006a564(lVar6 + 0x88,local_3c0);
  FUN_14003175c(uVar5,local_380,local_308,0);
  FUN_140082dac(local_380);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0);
  FUN_140012d98(local_308);
  FUN_14002a7c4(lVar6,local_44c,local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_360,"size2d");
  piVar7 = (int *)FUN_14006a64c(lVar6 + 0x88,local_360);
  if (*piVar7 == 0) {
    *piVar7 = 3;
    piVar7[4] = 0;
    piVar7[5] = 0;
    if (*(longlong *)(piVar7 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar7 + 0x10),piVar7);
    }
  }
  fVar1 = (float)piVar7[5];
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_360);
  fVar16 = fVar16 + fVar1 + fVar17;
  local_3a0[0] = local_340;
  local_438 = local_3e8;
  uVar5 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_340,"EULA");
  uVar9 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_3e8,"eula");
  uVar18 = FUN_140090fa8();
  local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              ((ulonglong)local_480 & 0xffffffffffffff00);
  local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)uVar5;
  lVar6 = FUN_140021288(param_1,uVar9,uVar18,fVar16);
  FUN_14002a7c4(lVar6,local_44c,local_450);
  local_478 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_478._4_4_,local_44c);
  local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_480._4_4_,local_450);
  local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT71(local_488._1_7_,1);
  FUN_14021eea0(lVar6,0xccb887ff,0xccb887ff,uVar14);
  FUN_1400300c8(lVar6,0x96);
  local_448 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_140211e7c;
  FUN_14003132c(local_308,&local_448);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0,
             "OnButtonSelected");
  uVar5 = FUN_14006a564(lVar6 + 0x88,local_3c0);
  FUN_14003175c(uVar5,local_360,local_308,0);
  FUN_140082dac(local_360);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0);
  FUN_140012d98(local_308);
  FUN_14002a7c4(lVar6,local_44c,local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_380,"size2d");
  piVar7 = (int *)FUN_14006a64c(lVar6 + 0x88,local_380);
  if (*piVar7 == 0) {
    *piVar7 = 3;
    piVar7[4] = 0;
    piVar7[5] = 0;
    if (*(longlong *)(piVar7 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar7 + 0x10),piVar7);
    }
  }
  fVar1 = (float)piVar7[5];
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_380);
  DAT_14040b600 = DAT_14040b600 + 232210.0;
  fVar16 = fVar16 + fVar1 + fVar17;
  local_3a0[0] = local_340;
  local_438 = local_3e8;
  uVar5 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    (local_340,"Set custom resolution");
  uVar9 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    (local_3e8,"ResolutionSettings");
  uVar18 = FUN_140090fa8();
  local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              ((ulonglong)local_480 & 0xffffffffffffff00);
  local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)uVar5;
  lVar6 = FUN_140021288(param_1,uVar9,uVar18,fVar16);
  FUN_14002a7c4(lVar6,local_44c,local_450);
  DAT_14040b5fc = DAT_14040b5fc - ((int)DAT_14040b5f8 + (int)DAT_14040b600);
  local_478 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_478._4_4_,local_44c);
  local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_480._4_4_,local_450);
  local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT71(local_488._1_7_,1);
  FUN_14021eea0(lVar6,0xccb887ff,0xccb887ff,uVar14);
  FUN_1400300c8(lVar6,0x96);
  local_448 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_140211e7c;
  FUN_14003132c(local_308,&local_448);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0,
             "OnButtonSelected");
  uVar5 = FUN_14006a564(lVar6 + 0x88,local_3c0);
  FUN_14003175c(uVar5,local_380,local_308,0);
  FUN_140082dac(local_380);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_3c0);
  FUN_140012d98(local_308);
  FUN_14002a7c4(lVar6,local_44c,local_450);
  DAT_14040b5fc = DAT_14040b5fc - ((int)DAT_14040b5f8 + (int)DAT_14040b600);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_360,"size2d");
  piVar7 = (int *)FUN_14006a64c(lVar6 + 0x88,local_360);
  if (*piVar7 == 0) {
    *piVar7 = 3;
    piVar7[4] = 0;
    piVar7[5] = 0;
    if (*(longlong *)(piVar7 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar7 + 0x10),piVar7);
    }
  }
  fVar1 = (float)piVar7[5];
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_360);
  local_448 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_448._4_4_,fVar16 + fVar1 + fVar17);
  local_480._0_4_ = local_440[0];
  local_488._0_4_ = fVar15;
  FUN_140215a34(param_1,&local_458,&local_448,uVar13);
  local_488._0_4_ = (float)local_440[0];
  FUN_140216188(param_1,uVar13,&local_448,fVar15);
  local_480 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_480._4_4_,local_440[0]);
  local_488 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_488._4_4_,fVar15);
  FUN_140216454(param_1,uVar13,&local_448,uVar13);
  uVar5 = FUN_140050a98(local_308,*(undefined8 *)(param_1 + 0x118));
  FUN_14000a524(local_268,uVar5);
  FUN_14002c1b4(local_268);
  _eh_vector_destructor_iterator_(local_268,0x48,6,FUN_1400983f0);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_2c0);
  return;
}