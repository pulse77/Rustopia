/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1401e1e6c(undefined8 param_1,undefined8 param_2)

{
  char cVar1;
  char cVar2;
  undefined4 uVar3;
  int iVar4;
  undefined8 uVar5;
  longlong lVar6;
  undefined8 uVar7;
  undefined4 *puVar8;
  longlong lVar9;
  float *pfVar10;
  longlong *plVar11;
  float fVar12;
  float fVar13;
  float fVar14;
  float fVar15;
  float fVar16;
  float fVar17;
  undefined1 auStack_1b8 [32];
  undefined4 local_198;
  undefined1 local_190;
  float local_188;
  float local_184;
  undefined8 local_180;
  float local_170;
  float local_16c;
  int local_168 [2];
  float local_160;
  float local_15c;
  float local_150;
  float local_14c;
  undefined8 local_140;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_138;
  undefined7 uStack_137;
  undefined8 local_128;
  ulonglong local_120;
  float local_118;
  float fStack_114;
  float local_110;
  float local_10c;
  ulonglong local_108;
  ulonglong local_100;
  undefined2 local_f8;
  float local_f0;
  float fStack_ec;
  float local_e8;
  float local_e4;
  undefined8 local_e0;
  ulonglong local_d8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_d0 [16];
  undefined8 local_c0;
  undefined8 local_b8;
  ulonglong local_b0;
  
  local_140 = 0xfffffffffffffffe;
  local_b0 = DAT_1403fff60 ^ (ulonglong)auStack_1b8;
  local_b8 = 0xf;
  lVar9 = 0;
  local_c0 = 0;
  local_d0[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_d0,"GenericDialog",0xd);
  if (DAT_14040b498 < 168.869) {
    DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
  }
  FUN_140004e60(&DAT_1403fe7d8,&DAT_140352c22,0);
  DAT_14040b498 = DAT_14040b498 + 194873.0;
  FUN_1401fec64(0);
  DAT_14040b498 = DAT_14040b498 + 9.0;
  uVar5 = FUN_1400a6e70();
  lVar6 = FUN_1401a9618(uVar5);
  if (lVar6 != 0) {
    uVar5 = FUN_1400a6e70();
    lVar6 = FUN_1401a9618(uVar5);
    if (*(longlong *)(lVar6 + 0x1c0) != 0) {
      uVar5 = FUN_1400a6e70();
      lVar6 = FUN_1401a9618(uVar5);
      (**(code **)(**(longlong **)(lVar6 + 0x1c0) + 0x20))();
      if (DAT_14040b498 < 48.4984) {
        DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
      }
    }
  }
  fVar12 = (float)FUN_1400910dc();
  cVar1 = FUN_14008fca0();
  if (cVar1 == '\0') {
    fVar12 = (float)FUN_1400910dc();
  }
  cVar1 = FUN_1400a15f4();
  if (cVar1 == '\0') {
    DAT_14040b494 = DAT_14040b494 + 0x2c;
    fVar12 = (float)FUN_1400910dc();
  }
  fVar17 = fVar12 + fVar12;
  fVar13 = (float)FUN_14008fc78();
  fVar13 = fVar13 - fVar17;
  fVar14 = (float)FUN_14008fc8c();
  fVar14 = fVar14 - fVar17;
  uVar5 = FUN_1400a6e70();
  lVar6 = FUN_1401a9618(uVar5);
  if (lVar6 != 0) {
    uVar5 = FUN_1400a6e70();
    uVar5 = FUN_1401a9618(uVar5);
    FUN_1402467d4(uVar5,2);
  }
  cVar1 = FUN_14008e470(param_2,"add_text_input");
  cVar2 = FUN_1400a15f4();
  if ((cVar2 == '\0') && (cVar1 != '\0')) {
    fVar13 = (float)FUN_14008fc78();
    fVar13 = fVar13 * 0.5 - fVar12;
    fVar14 = (float)FUN_14008fc8c();
    fVar14 = fVar14 - fVar17;
  }
  local_198 = 0;
  local_160 = fVar12;
  local_15c = fVar12;
  local_150 = fVar14;
  local_14c = fVar13;
  uVar5 = FUN_140021bc4(param_1,&local_160,&local_150,0x9f7d27d2);
  local_120 = 0xf;
  local_128 = 0;
  local_138 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004d38(&local_138,local_d0,0,0xffffffffffffffff);
  FUN_14001da1c(uVar5,&local_138);
  local_120 = 0xf;
  local_128 = 0;
  local_138 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_138,"game/gui_box_white.rttex",0x18);
  local_100 = 0xf;
  local_108 = 0;
  local_118 = (float)((uint)local_118 & 0xffffff00);
  FUN_140004e60(&local_118,"bmpBorderFileName",0x11);
  local_d8 = 0xf;
  local_e0 = 0;
  local_f0 = (float)((uint)local_f0 & 0xffffff00);
  FUN_140004e60(&local_f0,"RectRender",10);
  lVar6 = FUN_14001e44c(uVar5,&local_f0,0);
  uVar7 = FUN_14006a64c(lVar6 + 0x48,&local_118);
  FUN_1400985f0(uVar7,&local_138);
  if (0xf < local_d8) {
    FUN_140004184(CONCAT44(fStack_ec,local_f0),local_d8 + 1,1);
  }
  local_d8 = 0xf;
  local_e0 = 0;
  local_f0 = (float)((uint)local_f0 & 0xffffff00);
  if (0xf < local_100) {
    FUN_140004184(CONCAT44(fStack_114,local_118),local_100 + 1,1);
  }
  local_100 = 0xf;
  local_108 = 0;
  local_118 = (float)((uint)local_118 & 0xffffff00);
  if (0xf < local_120) {
    FUN_140004184(CONCAT71(uStack_137,local_138),local_120 + 1,1);
  }
  local_120 = 0xf;
  local_128 = 0;
  local_138 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_138,"borderColor",0xb);
  local_100 = 0xf;
  local_108 = 0;
  local_118 = (float)((uint)local_118 & 0xffffff00);
  FUN_140004e60(&local_118,"RectRender",10);
  lVar6 = FUN_14001e44c(uVar5,&local_118,0);
  puVar8 = (undefined4 *)FUN_14006a64c(lVar6 + 0x48,&local_138);
  *puVar8 = 5;
  puVar8[4] = 0xccb887ff;
  if (*(longlong *)(puVar8 + 0x10) != 0) {
    FUN_14000b018(*(longlong *)(puVar8 + 0x10),puVar8);
  }
  if (0xf < local_100) {
    FUN_140004184(CONCAT44(fStack_114,local_118),local_100 + 1,1);
  }
  local_100 = 0xf;
  local_108 = 0;
  local_118 = (float)((uint)local_118 & 0xffffff00);
  if (0xf < local_120) {
    FUN_140004184(CONCAT71(uStack_137,local_138),local_120 + 1,1);
  }
  DAT_14040b494 = DAT_14040b494 - ((int)DAT_14040b490 + (int)DAT_14040b498);
  fVar12 = (float)FUN_140090fa8();
  fVar17 = (float)FUN_140090fd4();
  DAT_14040b498 = DAT_14040b498 + 6.0;
  fVar15 = (float)FUN_140090fd4();
  fVar16 = (float)FUN_140090fa8();
  DAT_14040b494 = DAT_14040b494 + 0x48;
  local_184 = fVar13 - (fVar15 + fVar17);
  local_188 = fVar14 - (fVar16 + 10.0 + fVar12);
  local_180 = operator_new(0x1b0);
  if (local_180 != (void *)0x0) {
    local_110 = local_188;
    local_10c = local_184;
    local_108 = local_108 & 0xffffffffffff0000;
    local_100 = 0;
    local_f8 = 0;
    local_118 = fVar12;
    fStack_114 = fVar17;
    lVar9 = FUN_140046fe8(local_180,&local_118);
  }
  FUN_14001daa8(uVar5,lVar9);
  DAT_14040b498 = DAT_14040b498 + 3.0;
  cVar1 = FUN_1401e51a4(uVar5,param_2,local_168);
  if (cVar1 != '\0') {
    FUN_14002a3c4(&local_f0,*(undefined8 *)(lVar9 + 0x180),0,1);
    if (local_e8 - local_f0 <= local_188) {
      local_188 = local_e8 - local_f0;
    }
    if (local_e4 - fStack_ec <= local_184) {
      local_184 = local_e4 - fStack_ec;
    }
    DAT_14040b494 = DAT_14040b494 + 1;
    local_188 = local_188 + 10.0;
    DAT_14040b498 = DAT_14040b498 + 1810.42;
    local_184 = local_184 + 10.0;
    FUN_14002f254(lVar9,&local_188);
    local_188 = local_188 + fVar12 + 20.0;
    local_184 = local_184 + fVar17 + 10.0;
    FUN_14002f254(uVar5,&local_188);
    fVar12 = (float)FUN_14008fc78();
    fVar14 = local_184 * 0.5;
    fVar13 = (float)FUN_14008fc8c();
    local_180 = (void *)CONCAT44(fVar12 * 0.5 - fVar14,fVar13 * 0.5 - local_188 * 0.5);
    if (DAT_14040b498 < 98.5657) {
      DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
    }
    cVar1 = FUN_1400a15f4();
    if ((cVar1 == '\0') && (0 < local_168[0])) {
      lVar6 = FUN_14002f318(local_168,uVar5);
      local_180 = (void *)CONCAT44(*(undefined4 *)(lVar6 + 4),(undefined4)local_180);
    }
    FUN_14002f3ec(uVar5,&local_180);
  }
  local_120 = 0xf;
  local_128 = 0;
  local_138 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_138,"button_quick_exit",0x11);
  lVar6 = FUN_14001dc6c(uVar5,&local_138);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_138);
  DAT_14040b498 = DAT_14040b498 + 199566.0;
  if (lVar6 != 0) {
    fVar12 = (float)FUN_14008fc8c();
    fVar12 = fVar12 * 0.0009765625;
    local_180 = (void *)CONCAT44(fVar12,fVar12);
    FUN_14002f584(lVar6,&local_180);
    pfVar10 = (float *)FUN_14002f180(local_168,uVar5);
    local_180 = (void *)CONCAT44(fVar12 * -12.0,*pfVar10 - fVar12 * 32.0);
    FUN_14002f3ec(lVar6,&local_180);
    DAT_14040b498 = DAT_14040b498 + 24534.7;
  }
  local_120 = 0xf;
  local_128 = 0;
  local_138 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_138,&DAT_14035317c,4);
  lVar6 = FUN_1400a6e18();
  uVar7 = FUN_14001dc6c(lVar6 + 0x908,&local_138);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_138);
  uVar3 = FUN_1400068b8();
  FUN_140026198(uVar7,0,uVar3);
  local_120 = 0xf;
  local_128 = 0;
  local_138 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_138,&DAT_14035319c,4);
  lVar6 = FUN_1400a6e18();
  uVar7 = FUN_14001dc6c(lVar6 + 0x908,&local_138);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_138);
  uVar3 = FUN_1400068b8();
  FUN_140026198(uVar7,0,uVar3);
  local_120 = 0xf;
  local_128 = 0;
  local_138 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_138,"FRIENDS",7);
  lVar6 = FUN_1400a6e18();
  uVar7 = FUN_14001dc6c(lVar6 + 0x908);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_138);
  FUN_1400068b8();
  FUN_140026198(uVar7);
  local_128 = 0;
  local_120 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_138,false,0);
  FUN_140004e60(&local_138,"GemTouch",8);
  lVar6 = FUN_1400a6e18();
  uVar7 = FUN_14001dc6c(lVar6 + 0x908,&local_138);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_138);
  uVar3 = FUN_1400068b8();
  FUN_140026198(uVar7,0,uVar3);
  iVar4 = FUN_1402d3d58();
  if (iVar4 % 100 == 0x4c) {
    DAT_14040b498 = DAT_14040b498 + (float)(int)DAT_14040b490;
  }
  local_128 = 0;
  local_120 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_138,false,0);
  FUN_140004e60(&local_138,"BuxEnt",6);
  lVar6 = FUN_1400a6e18();
  uVar7 = FUN_14001dc6c(lVar6 + 0x908);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_138);
  FUN_1400068b8();
  FUN_140026198(uVar7);
  local_128 = 0;
  local_120 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_138,false,0);
  FUN_140004e60(&local_138,"EVENTS",6);
  lVar6 = FUN_1400a6e18();
  uVar7 = FUN_14001dc6c(lVar6 + 0x908,&local_138);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_138);
  uVar3 = FUN_1400068b8();
  FUN_140026198(uVar7,0,uVar3);
  FUN_14002f180(&local_170,uVar5);
  local_180 = (void *)CONCAT44(0x41a80000,local_170);
  FUN_14002f254(uVar5,&local_180);
  local_198 = 0;
  FUN_140027798(uVar5,&local_180,1000,6);
  pfVar10 = (float *)FUN_14002f180(&local_180,lVar9);
  local_170 = *pfVar10;
  local_16c = pfVar10[1];
  local_180 = (void *)CONCAT44(0x41a80000,local_170);
  FUN_14002f254(lVar9,&local_180);
  local_160 = local_170;
  local_15c = local_16c;
  local_198 = 0;
  FUN_140027798(lVar9,&local_160,900,6);
  FUN_1400239c8(lVar9,1);
  uVar3 = FUN_1400068b8();
  FUN_140023d4c(lVar9,1,800,uVar3);
  plVar11 = (longlong *)FUN_1400a20b8();
  local_128 = 0;
  local_120 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_138,false,0);
  FUN_140004e60(&local_138,"audio/dialog_open.wav",0x15);
  local_190 = 0;
  local_198 = CONCAT31(local_198._1_3_,1);
  (**(code **)(*plVar11 + 0x18))(plVar11,&local_138,0,0);
  DAT_14040b498 = DAT_14040b498 + 94393.7;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_d0);
  return uVar5;
}
