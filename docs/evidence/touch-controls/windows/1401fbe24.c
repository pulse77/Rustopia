void FUN_1401fbe24(void)
{
  char cVar1;
  undefined8 uVar2;
  longlong lVar3;
  undefined8 uVar4;
  longlong lVar5;
  undefined8 uVar6;
  undefined8 uVar7;
  undefined8 uVar8;
  undefined4 *puVar9;
  float fVar10;
  float fVar11;
  float fVar12;
  undefined1 auStack_188 [32];
  undefined4 local_168;
  float local_164;
  undefined1 local_160 [8];
  undefined1 local_158 [4];
  float local_154;
  undefined1 local_150 [4];
  float local_14c;
  undefined1 local_148 [4];
  float local_144;
  undefined1 local_140 [4];
  float local_13c;
  undefined8 local_138;
  undefined1 local_130;
  undefined7 uStack_12f;
  undefined8 local_120;
  ulonglong local_118;
  undefined1 local_110;
  undefined7 uStack_10f;
  undefined8 local_100;
  ulonglong local_f8;
  undefined1 local_f0;
  undefined7 uStack_ef;
  undefined8 local_e0;
  ulonglong local_d8;
  undefined1 local_d0;
  undefined7 uStack_cf;
  undefined8 local_c0;
  ulonglong local_b8;
  undefined1 local_b0;
  undefined7 uStack_af;
  undefined8 local_a0;
  ulonglong local_98;
  undefined1 local_90;
  undefined7 uStack_8f;
  undefined8 local_80;
  ulonglong local_78;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_70 [16];
  undefined8 local_60;
  undefined8 local_58;
  ulonglong local_50;
  local_138 = 0xfffffffffffffffe;
  local_50 = DAT_1403fff60 ^ (ulonglong)auStack_188;
  uVar2 = FUN_1400a6e70();
  cVar1 = FUN_1401aac0c(uVar2);
  if (cVar1 != '\0') {
    lVar3 = FUN_1400a6e70();
    FUN_14022bf40(*(undefined8 *)(lVar3 + 0x238));
  }
  local_118 = 0xf;
  local_120 = 0;
  local_130 = 0;
  FUN_140004e60(&local_130,"TouchControlsBG",0xf);
  uVar2 = FUN_140008a50();
  lVar3 = FUN_14001dc6c(uVar2,&local_130);
  if (0xf < local_118) {
    FUN_140004184(CONCAT71(uStack_12f,local_130),local_118 + 1,1);
  }
  local_118 = 0xf;
  local_120 = 0;
  local_130 = 0;
  if (lVar3 != 0) {
    local_f8 = 0xf;
    local_100 = 0;
    local_110 = 0;
    FUN_140004e60(&local_110,"TouchLeft",9);
    uVar2 = FUN_14001dc6c(lVar3,&local_110);
    if (0xf < local_f8) {
      FUN_140004184(CONCAT71(uStack_10f,local_110),local_f8 + 1,1);
    }
    local_f8 = 0xf;
    local_100 = 0;
    local_110 = 0;
    _DAT_14040b4c4 = _DAT_14040b4c4 + 1;
    local_d8 = 0xf;
    local_e0 = 0;
    local_f0 = 0;
    FUN_140004e60(&local_f0,"TouchRight",10);
    uVar4 = FUN_14001dc6c(lVar3,&local_f0);
    if (0xf < local_d8) {
      FUN_140004184(CONCAT71(uStack_ef,local_f0),local_d8 + 1,1);
    }
    local_d8 = 0xf;
    local_e0 = 0;
    local_f0 = 0;
    local_b8 = 0xf;
    local_c0 = 0;
    local_d0 = 0;
    FUN_140004e60(&local_d0,"JumpButton",10);
    lVar5 = FUN_14001dc6c(lVar3,&local_d0);
    if (0xf < local_b8) {
      FUN_140004184(CONCAT71(uStack_cf,local_d0),local_b8 + 1,1);
    }
    local_b8 = 0xf;
    local_c0 = 0;
    local_d0 = 0;
    local_98 = 0xf;
    local_a0 = 0;
    local_b0 = 0;
    FUN_140004e60(&local_b0,"JumpWideButton",0xe);
    uVar6 = FUN_14001dc6c(lVar3,&local_b0);
    if (0xf < local_98) {
      FUN_140004184(CONCAT71(uStack_af,local_b0),local_98 + 1,1);
    }
    local_98 = 0xf;
    local_a0 = 0;
    local_b0 = 0;
    local_78 = 0xf;
    local_80 = 0;
    local_90 = 0;
    FUN_140004e60(&local_90,"PunchButton",0xb);
    lVar3 = FUN_14001dc6c(lVar3,&local_90);
    if (0xf < local_78) {
      FUN_140004184(CONCAT71(uStack_8f,local_90),local_78 + 1,1);
    }
    local_78 = 0xf;
    local_80 = 0;
    local_90 = 0;
    local_118 = 0xf;
    local_120 = 0;
    local_130 = 0;
    FUN_140004e60(&local_130,"ToolSelectMenu",0xe);
    uVar7 = FUN_140008a50();
    uVar7 = FUN_14001dc6c(uVar7,&local_130);
    if (0xf < local_118) {
      FUN_140004184(CONCAT71(uStack_12f,local_130),local_118 + 1,1);
    }
    local_118 = 0xf;
    local_120 = 0;
    local_130 = 0;
    local_58 = 0xf;
    local_60 = 0;
    local_70[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_70,"ItemsParent",0xb);
    uVar8 = FUN_140008a50();
    uVar8 = FUN_14001dc6c(uVar8,local_70);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_70);
    FUN_14002f180(local_158,uVar2);
    DAT_14040b4c8 = DAT_14040b4c8 + 86965.7;
    FUN_14002f180(local_150,lVar5);
    FUN_14002f318(local_140,uVar8);
    FUN_14002f180(local_148,uVar7);
    fVar10 = (float)FUN_14008fc78();
    fVar11 = local_154;
    if (local_154 <= local_14c) {
      fVar11 = local_14c;
    }
    if (local_13c <= fVar10 - local_144) {
      fVar10 = local_144 + local_13c;
    }
    fVar12 = (fVar10 - fVar11) + ABS(fVar11 - local_14c) * 0.5;
    fVar10 = (fVar10 - fVar11) + ABS(fVar11 - local_154) * 0.5;
    puVar9 = (undefined4 *)FUN_14002f318(local_160,uVar2);
    local_168 = *puVar9;
    local_164 = fVar10;
    FUN_14002f3ec(uVar2,&local_168);
    puVar9 = (undefined4 *)FUN_14002f318(local_160,uVar4);
    local_168 = *puVar9;
    local_164 = fVar10;
    FUN_14002f3ec(uVar4,&local_168);
    FUN_1400910b0(0);
    if (DAT_14040b4c8 < 15.5635) {
      _DAT_14040b4c4 = _DAT_14040b4c4 - DAT_14040b4c0;
    }
    if (lVar5 != 0) {
      DAT_14040b4c8 = DAT_14040b4c8 + 8.0;
      puVar9 = (undefined4 *)FUN_14002f318(local_160,lVar5);
      local_168 = *puVar9;
      _DAT_14040b4c4 = _DAT_14040b4c4 - ((int)DAT_14040b4c0 + (int)DAT_14040b4c8);
      local_164 = fVar12;
      FUN_14002f3ec(lVar5,&local_168);
    }
    puVar9 = (undefined4 *)FUN_14002f318(local_160,uVar6);
    local_168 = *puVar9;
    local_164 = fVar12;
    FUN_14002f3ec(uVar6,&local_168);
    if (lVar3 != 0) {
      puVar9 = (undefined4 *)FUN_14002f318(local_160,lVar3);
      local_168 = *puVar9;
      local_164 = fVar12;
      FUN_14002f3ec(lVar3,&local_168);
    }
  }
  return;
}