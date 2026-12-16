void FUN_1401fc91c(void)
{
  float fVar1;
  int iVar2;
  undefined8 uVar3;
  int *piVar4;
  longlong lVar5;
  longlong lVar6;
  float *pfVar7;
  float *pfVar8;
  float fVar9;
  float fVar10;
  undefined1 auStack_b8 [32];
  undefined1 local_98 [8];
  undefined1 local_90 [8];
  undefined8 local_88;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_80;
  undefined7 uStack_7f;
  undefined8 local_70;
  ulonglong local_68;
  float local_60;
  float fStack_5c;
  float local_58;
  float local_54;
  undefined8 local_50;
  ulonglong local_48;
  ulonglong local_40;
  local_88 = 0xfffffffffffffffe;
  local_40 = DAT_1403fff60 ^ (ulonglong)auStack_b8;
  fVar9 = DAT_14040b594 * 0.5;
  local_68 = 0xf;
  local_70 = 0;
  local_80 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_80,"addJump",7);
  uVar3 = FUN_1400a6e18();
  piVar4 = (int *)FUN_1400a4594(uVar3,&local_80);
  if (*piVar4 == 0) {
    *piVar4 = 5;
    piVar4[4] = 0;
    if (*(longlong *)(piVar4 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar4 + 0x10),piVar4);
    }
  }
  iVar2 = piVar4[4];
  if (0xf < local_68) {
    FUN_140004184(CONCAT71(uStack_7f,local_80),local_68 + 1,1);
  }
  if (iVar2 == 0) {
    fVar9 = DAT_14040b594 * 0.1;
  }
  local_68 = 0xf;
  local_70 = 0;
  local_80 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_80,"TouchLeft",9);
  uVar3 = FUN_140008a50();
  lVar5 = FUN_14001dc6c(uVar3,&local_80);
  if (0xf < local_68) {
    FUN_140004184(CONCAT71(uStack_7f,local_80),local_68 + 1,1);
  }
  local_68 = 0xf;
  local_70 = 0;
  local_80 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  local_48 = 0xf;
  local_50 = 0;
  local_60 = (float)((uint)local_60 & 0xffffff00);
  FUN_140004e60(&local_60,"TouchRight",10);
  uVar3 = FUN_140008a50();
  lVar6 = FUN_14001dc6c(uVar3,&local_60);
  if (0xf < local_48) {
    FUN_140004184(CONCAT44(fStack_5c,local_60),local_48 + 1,1);
  }
  local_48 = 0xf;
  local_50 = 0;
  local_60 = (float)((uint)local_60 & 0xffffff00);
  if ((lVar5 != 0) && (lVar6 != 0)) {
    pfVar7 = (float *)FUN_14002f318(local_98,lVar6);
    pfVar8 = (float *)FUN_14002f180(local_90,lVar6);
    fVar10 = *pfVar7;
    fVar1 = *pfVar8;
    pfVar7 = (float *)FUN_14002f180(local_90,lVar5);
    pfVar8 = (float *)FUN_14002f318(local_98,lVar5);
    fVar10 = ((fVar10 - fVar1) - (*pfVar7 + *pfVar8)) * 0.5;
    local_60 = DAT_14040b594 * 0.5;
    _DAT_14040b4c4 = _DAT_14040b4c4 + 0x44;
    fStack_5c = fVar9;
    local_58 = fVar10;
    local_54 = local_60;
    FUN_14002adc8(lVar5,&local_60);
    local_68 = 0xf;
    local_70 = 0;
    local_80 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_80,"TouchRight",10);
    uVar3 = FUN_140008a50();
    lVar5 = FUN_14001dc6c(uVar3,&local_80);
    if (0xf < local_68) {
      FUN_140004184(CONCAT71(uStack_7f,local_80),local_68 + 1,1);
    }
    local_68 = 0xf;
    local_70 = 0;
    local_80 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    if (lVar5 != 0) {
      local_58 = DAT_14040b594 * 0.5;
      local_60 = fVar10;
      fStack_5c = fVar9;
      local_54 = local_58;
      FUN_14002adc8(lVar5,&local_60);
    }
    local_68 = 0xf;
    local_70 = 0;
    local_80 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_80,"addJump",7);
    uVar3 = FUN_1400a6e18();
    piVar4 = (int *)FUN_1400a4594(uVar3,&local_80);
    if (*piVar4 == 0) {
      *piVar4 = 5;
      piVar4[4] = 0;
      if (*(longlong *)(piVar4 + 0x10) != 0) {
        FUN_14000b018(*(longlong *)(piVar4 + 0x10),piVar4);
      }
    }
    iVar2 = piVar4[4];
    if (0xf < local_68) {
      FUN_140004184(CONCAT71(uStack_7f,local_80),local_68 + 1,1);
    }
    local_68 = 0xf;
    local_70 = 0;
    local_80 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    if (iVar2 == 0) {
      FUN_140004e60(&local_80,"JumpWideButton",0xe);
      uVar3 = FUN_140008a50();
      FUN_14002438c(&local_80,uVar3);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_80);
      local_68 = 0xf;
      local_70 = 0;
      local_80 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_80,"JumpWideButton",0xe);
      uVar3 = FUN_140008a50();
      uVar3 = FUN_14001dc6c(uVar3,&local_80);
      FUN_14002f648(uVar3,0);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_80);
    }
    else {
      FUN_140004e60(&local_80,"JumpWideButton",0xe);
      uVar3 = FUN_140008a50();
      FUN_140024174(&local_80,uVar3);
      if (0xf < local_68) {
        FUN_140004184(CONCAT71(uStack_7f,local_80),local_68 + 1,1);
      }
      local_68 = 0xf;
      local_70 = 0;
      local_80 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_80,"JumpWideButton");
      uVar3 = FUN_140008a50();
      uVar3 = FUN_14001dc6c(uVar3,&local_80);
      FUN_14002f648(uVar3,1);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_80,true,0);
    }
  }
  return;
}