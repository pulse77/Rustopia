
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400e1a7c(longlong param_1)

{
  undefined8 uVar1;
  undefined8 uVar2;
  undefined1 auStack_a8 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_88;
  undefined8 local_80;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_78 [16];
  undefined8 local_68;
  undefined8 local_60;
  undefined8 local_58 [3];
  ulonglong local_40;
  ulonglong local_38;
  
  local_80 = 0xfffffffffffffffe;
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_a8;
  DAT_14040a8ac = DAT_14040a8ac + 1;
  local_88 = local_78;
  local_60 = 0xf;
  local_68 = 0;
  local_78[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_78,"game/player_head.rttex",0x16);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0x50) = uVar1;
  if (0xf < local_40) {
    FUN_140004184(local_58[0],local_40 + 1,1);
  }
  FUN_140080d10(*(undefined8 *)(param_1 + 0x50),0);
  FUN_1400824f4(*(undefined8 *)(param_1 + 0x50),0x20,0x20);
  local_88 = local_78;
  local_60 = 0xf;
  local_68 = 0;
  local_78[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_78,"game/player_severedhead.rttex",0x1d);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0x58) = uVar1;
  if (0xf < local_40) {
    FUN_140004184(local_58[0],local_40 + 1,1);
  }
  FUN_140080d10(*(undefined8 *)(param_1 + 0x58),0);
  FUN_1400824f4(*(undefined8 *)(param_1 + 0x58),0x20,0x10);
  local_88 = local_78;
  local_60 = 0xf;
  local_68 = 0;
  local_78[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_78,"game/pom.rttex",0xe);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0xb8) = uVar1;
  if (0xf < local_40) {
    FUN_140004184(local_58[0],local_40 + 1,1);
  }
  FUN_140080d10(*(undefined8 *)(param_1 + 0xb8),0);
  DAT_14040a8ac = DAT_14040a8ac + 0x3a;
  FUN_1400824f4(*(undefined8 *)(param_1 + 0xb8),4,8);
  local_88 = local_78;
  local_60 = 0xf;
  local_68 = 0;
  local_78[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_78,"game/player_arm.rttex",0x15);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0x60) = uVar1;
  if (0xf < local_40) {
    FUN_140004184(local_58[0],local_40 + 1,1);
  }
  FUN_140080d10(*(undefined8 *)(param_1 + 0x60),0);
  if (DAT_14040a8b0 < 88.2413) {
    DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
  }
  FUN_1400824f4(*(undefined8 *)(param_1 + 0x60),6,10);
  local_88 = local_78;
  local_60 = 0xf;
  local_68 = 0;
  local_78[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_78,"game/player_arm_thumbsup.rttex",0x1e);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0x98) = uVar1;
  if (0xf < local_40) {
    FUN_140004184(local_58[0],local_40 + 1,1);
  }
  if (DAT_14040a8b0 < 60.5051) {
    DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
  }
  FUN_140080d10(*(undefined8 *)(param_1 + 0x98),0);
  FUN_1400824f4(*(undefined8 *)(param_1 + 0x98),8,10);
  local_88 = local_78;
  local_60 = 0xf;
  local_68 = 0;
  local_78[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_78,"game/player_puncharm.rttex",0x1a);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0x88) = uVar1;
  if (0xf < local_40) {
    FUN_140004184(local_58[0],local_40 + 1,1);
  }
  FUN_140080d10(*(undefined8 *)(param_1 + 0x88),0);
  FUN_1400824f4(*(undefined8 *)(param_1 + 0x88),0x14,0x30);
  local_88 = local_78;
  local_60 = 0xf;
  local_68 = 0;
  local_78[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_78,"game/player_face.rttex",0x16);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0x78) = uVar1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_58);
  FUN_140080d10(*(undefined8 *)(param_1 + 0x78),0);
  FUN_1400824b0(*(undefined8 *)(param_1 + 0x78),8,8);
  local_88 = local_78;
  local_60 = 0xf;
  local_68 = 0;
  local_78[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_78,"game/player_eyes.rttex",0x16);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0x68) = uVar1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_58);
  FUN_140080d10(*(undefined8 *)(param_1 + 0x68),0);
  FUN_1400824b0(*(undefined8 *)(param_1 + 0x68),8,8);
  local_88 = local_78;
  local_60 = 0xf;
  local_68 = 0;
  local_78[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_78,"game/player_eyes2.rttex",0x17);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0x70) = uVar1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_58);
  FUN_140080d10(*(undefined8 *)(param_1 + 0x70),0);
  FUN_1400824b0(*(undefined8 *)(param_1 + 0x70),8,8);
  local_88 = local_78;
  local_60 = 0xf;
  local_68 = 0;
  local_78[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_78,"game/player_extraleg.rttex",0x1a);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0x90) = uVar1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_58);
  FUN_140080d10(*(undefined8 *)(param_1 + 0x90),0);
  FUN_1400824b0(*(undefined8 *)(param_1 + 0x90));
  DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
  local_88 = local_78;
  local_68 = 0;
  local_60 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_78,false,0);
  FUN_140004e60(local_78,"game/player_horsepants.rttex",0x1c);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0xa0) = uVar1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_58);
  FUN_140080d10(*(undefined8 *)(param_1 + 0xa0),0);
  FUN_1400824f4(*(undefined8 *)(param_1 + 0xa0));
  local_88 = local_78;
  local_68 = 0;
  local_60 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_78,false,0);
  FUN_140004e60(local_78,"game/player_sit.rttex",0x15);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0xa8) = uVar1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_58);
  FUN_140080d10(*(undefined8 *)(param_1 + 0xa8),0);
  FUN_1400824f4(*(undefined8 *)(param_1 + 0xa8));
  local_88 = local_78;
  local_68 = 0;
  local_60 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_78,false,0);
  FUN_140004e60(local_78,"game/lb9_back.rttex",0x13);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0xc0) = uVar1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_58);
  FUN_140080d10(*(undefined8 *)(param_1 + 0xc0),0);
  FUN_1400824b0(*(undefined8 *)(param_1 + 0xc0));
  DAT_14040a8b0 = DAT_14040a8b0 + 142034.0;
  local_88 = local_78;
  local_68 = 0;
  local_60 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_78,false,0);
  FUN_140004e60(local_78,"game/lb9_parts.rttex",0x14);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 200) = uVar1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_58);
  DAT_14040a8b0 = DAT_14040a8b0 + 3.0;
  FUN_140080d10(*(undefined8 *)(param_1 + 200),0);
  FUN_1400824f4(*(undefined8 *)(param_1 + 200));
  local_88 = local_78;
  local_68 = 0;
  local_60 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_78,false,0);
  FUN_140004e60(local_78,"game/ld_wn.rttex",0x10);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0xd0) = uVar1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_58);
  FUN_140080d10(*(undefined8 *)(param_1 + 0xd0),0);
  FUN_1400824f4(*(undefined8 *)(param_1 + 0xd0));
  local_88 = local_78;
  local_68 = 0;
  local_60 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_78,false,0);
  FUN_140004e60(local_78,"game/ld_wn2.rttex",0x11);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0xd8) = uVar1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_58);
  DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
  FUN_140080d10(*(undefined8 *)(param_1 + 0xd8),0);
  FUN_1400824f4(*(undefined8 *)(param_1 + 0xd8));
  local_88 = local_78;
  local_68 = 0;
  local_60 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_78,false,0);
  FUN_140004e60(local_78,"game/player_sleeve.rttex",0x18);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0xe0) = uVar1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_58);
  FUN_140080d10(*(undefined8 *)(param_1 + 0xe0),0);
  DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
  FUN_1400824f4(*(undefined8 *)(param_1 + 0xe0));
  local_88 = local_78;
  local_68 = 0;
  local_60 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_78,false,0);
  FUN_140004e60(local_78,"game/lkat.rttex",0xf);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0xe8) = uVar1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_58);
  FUN_140080d10(*(undefined8 *)(param_1 + 0xe8),0);
  FUN_1400824b0(*(undefined8 *)(param_1 + 0xe8));
  local_88 = local_78;
  local_68 = 0;
  local_60 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_78,false,0);
  FUN_140004e60(local_78,"game/pbod.rttex",0xf);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0xf0) = uVar1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_58);
  FUN_140080d10(*(undefined8 *)(param_1 + 0xf0),0);
  DAT_14040a8b0 = DAT_14040a8b0 + 1.0;
  FUN_1400824b0(*(undefined8 *)(param_1 + 0xf0));
  local_88 = local_78;
  local_68 = 0;
  local_60 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_78,false,0);
  FUN_140004e60(local_78,"game/pbodrot.rttex",0x12);
  uVar1 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar1,local_58,local_78);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0xf8) = uVar1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_58);
  if (*(longlong *)(param_1 + 0xf8) != 0) {
    FUN_140080d10(*(longlong *)(param_1 + 0xf8),0);
    DAT_14040a8ac = DAT_14040a8ac + 0x4d;
    FUN_1400824b0(*(undefined8 *)(param_1 + 0xf8),1,1);
  }
  local_88 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_58;
  uVar1 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_58,
                     "game/prez.rttex");
  uVar2 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar2,local_78,uVar1);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0x108) = uVar1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_78);
  FUN_140080d10(*(undefined8 *)(param_1 + 0x108),0);
  FUN_1400824f4(*(undefined8 *)(param_1 + 0x108),0x20,0x20);
  local_88 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_58;
  uVar1 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_58,
                     "game/sp_tran.rttex");
  uVar2 = FUN_1400a6e18();
  uVar1 = FUN_1400a5b5c(uVar2,local_78,uVar1);
  uVar2 = FUN_140008a6c();
  uVar1 = FUN_14006970c(uVar2,uVar1,0);
  *(undefined8 *)(param_1 + 0x100) = uVar1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_78);
  FUN_140080d10(*(undefined8 *)(param_1 + 0x100),0);
  FUN_1400824f4(*(undefined8 *)(param_1 + 0x100),0x20,0x20);
  DAT_14040a8b0 = DAT_14040a8b0 + 11514.6;
  *(undefined4 *)(param_1 + 0x3c) = 0;
  DAT_14040a8b0 = DAT_14040a8b0 + 8751.35;
  return;
}


