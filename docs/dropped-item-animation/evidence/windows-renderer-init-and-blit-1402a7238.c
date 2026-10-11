/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_1402a7238(undefined8 *param_1)

{
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar1;
  int iVar2;
  undefined8 *puVar3;
  undefined8 *puVar4;
  undefined8 uVar5;
  undefined4 *puVar6;
  undefined8 uVar7;
  longlong lVar8;
  undefined4 uVar9;
  undefined1 auStack_e8 [32];
  undefined ***local_c8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_b8 [16];
  undefined8 local_a8;
  undefined8 local_a0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_98 [2];
  undefined8 local_88;
  undefined8 *local_80;
  undefined **local_78;
  undefined8 *local_70;
  ulonglong local_60;
  undefined ***local_40;
  ulonglong local_38;

  local_88 = 0xfffffffffffffffe;
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_e8;
  *param_1 = WorldRenderer::vftable;
  local_80 = param_1;
  FUN_14028c3c0(param_1 + 10);
  FUN_1402a6bd0(param_1 + 0xf);
  FUN_140199ef4(param_1 + 0x19);
  puVar3 = param_1 + 0x20;
  param_1[0x23] = 0xf;
  param_1[0x22] = 0;
  if (0xf < (ulonglong)param_1[0x23]) {
    puVar3 = (undefined8 *)*puVar3;
  }
  *(undefined1 *)puVar3 = 0;
  param_1[0x2c] = 0;
  FUN_1400a813c(param_1 + 0x2d);
  FUN_14015de58(param_1 + 0x32e);
  FUN_140086674(param_1 + 0x332);
  param_1[0x46b] = 0;
  puVar3 = param_1 + 0x470;
  param_1[0x473] = 0xf;
  param_1[0x472] = 0;
  puVar4 = puVar3;
  if (0xf < (ulonglong)param_1[0x473]) {
    puVar4 = (undefined8 *)*puVar3;
  }
  *(undefined1 *)puVar4 = 0;
  param_1[0x484] = 0;
  param_1[0x485] = 0;
  pbVar1 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)(param_1 + 0x487);
  *(undefined8 *)pbVar1 = 0;
  param_1[0x488] = 0;
  local_98[0] = pbVar1;
  uVar5 = FUN_140253c78(pbVar1);
  *(undefined8 *)pbVar1 = uVar5;
  FUN_1401a06c0(param_1 + 0x489);
  FUN_14019e218(param_1 + 0x48d);
  FUN_1401cc434(param_1 + 0x493);
  pbVar1 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)(param_1 + 0x499);
  *(undefined8 *)pbVar1 = 0;
  param_1[0x49a] = 0;
  local_98[0] = pbVar1;
  uVar5 = FUN_140253c78(pbVar1);
  *(undefined8 *)pbVar1 = uVar5;
  param_1[0x49b] = 0;
  param_1[0x49c] = 0;
  pbVar1 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)(param_1 + 0x49d);
  *(undefined8 *)pbVar1 = 0;
  param_1[0x49e] = 0;
  local_98[0] = pbVar1;
  uVar5 = FUN_140253c78(pbVar1);
  *(undefined8 *)pbVar1 = uVar5;
  FUN_14028d9bc(param_1 + 0x49f);
  param_1[0x4a4] = 0;
  param_1[0x4a5] = 0;
  pbVar1 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)(param_1 + 0x4a6);
  *(undefined8 *)pbVar1 = 0;
  param_1[0x4a7] = 0;
  local_98[0] = pbVar1;
  uVar5 = FUN_140253c78(pbVar1);
  *(undefined8 *)pbVar1 = uVar5;
  param_1[0x4a8] = 0;
  param_1[0x4a9] = 0;
  param_1[0x4aa] = 0;
  pbVar1 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)(param_1 + 0x4ac);
  *(undefined8 *)pbVar1 = 0;
  param_1[0x4ad] = 0;
  local_98[0] = pbVar1;
  uVar5 = FUN_14029d3f4(pbVar1,0,0);
  *(undefined8 *)pbVar1 = uVar5;
  DAT_14050be90 = DAT_14050be90 + 257932.0;
  *(undefined4 *)(param_1 + 0x32c) = 0;
  DAT_14050be90 = DAT_14050be90 + 143786.0;
  puVar6 = (undefined4 *)((longlong)param_1 + 0x23e4);
  lVar8 = 0xe;
  do {
    puVar6[-0xe] = 0;
    *puVar6 = 0;
    puVar6 = puVar6 + 1;
    lVar8 = lVar8 + -1;
  } while (lVar8 != 0);
  *(undefined1 *)(param_1 + 0x46e) = 0;
  *(undefined1 *)(param_1 + 0x46d) = 0;
  *(undefined1 *)((longlong)param_1 + 0xc4) = 0;
  *(undefined1 *)(param_1 + 0x2a) = 0;
  DAT_14050be8c = DAT_14050be8c + 1;
  *(undefined4 *)((longlong)param_1 + 0x14c) = 0;
  DAT_14050be8c = DAT_14050be8c + 0x3c;
  FUN_140004e60(puVar3,&DAT_14036c72b,0);
  param_1[0x46f] = 0;
  *(undefined4 *)((longlong)param_1 + 0x13c) = 0x3e19999a;
  *(undefined8 *)((longlong)param_1 + 0x1964) = 200;
  param_1[0x2b] = 0;
  iVar2 = FUN_1402d3d58();
  if (iVar2 % 100 == 0x30) {
    DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
  }
  param_1[1] = 0;
  param_1[0x28] = 0;
  if (DAT_14050be90 < 170.466) {
    DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
  }
  uVar9 = FUN_14008c478(iVar2 % 100,0x43700000);
  *(undefined4 *)(param_1 + 0x29) = uVar9;
  *(undefined4 *)((longlong)param_1 + 0x124) = 0xffffffff;
  *(undefined4 *)((longlong)param_1 + 0x134) = 0;
  *(undefined4 *)((longlong)param_1 + 300) = 0xffffffff;
  *(undefined4 *)(param_1 + 0x26) = 0xffffffff;
  DAT_14050be8c = DAT_14050be8c + 0x24;
  *(undefined4 *)(param_1 + 0x27) = 0;
  iVar2 = FUN_1402d3d58();
  if (iVar2 % 100 == 0x16) {
    DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
  }
  param_1[0x46c] = 0;
  DAT_14050be90 = DAT_14050be90 + 57609.5;
  *(undefined4 *)((longlong)param_1 + 0x236c) = 0;
  *(undefined4 *)(param_1 + 0x18) = 0x17;
  DAT_14050be8c = DAT_14050be8c + 1;
  param_1[0x10] = param_1;
  param_1[0x17] = 0;
  local_98[0] = local_b8;
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_b8,"game/crack.rttex",0x10);
  uVar5 = FUN_1400a6e18();
  uVar5 = FUN_1400a5b5c(uVar5,&local_78,local_b8);
  uVar7 = FUN_140008a6c();
  uVar5 = FUN_14006970c(uVar7,uVar5,0);
  param_1[2] = uVar5;
  if (0xf < local_60) {
    FUN_140004184(local_78,local_60 + 1,1);
  }
  if (*(int *)(param_1[2] + 0x80) == 1) {
    DAT_14050be8c = DAT_14050be8c + 0xd;
    *(undefined4 *)(param_1[2] + 0x3c) = 4;
    FUN_140080d10(param_1[2],0);
    FUN_1400824f4(param_1[2],0x20,0x20);
  }
  local_98[0] = local_b8;
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_b8,"game/water.rttex",0x10);
  uVar5 = FUN_1400a6e18();
  uVar5 = FUN_1400a5b5c(uVar5,&local_78,local_b8);
  uVar7 = FUN_140008a6c();
  uVar5 = FUN_14006970c(uVar7,uVar5,0);
  param_1[6] = uVar5;
  if (0xf < local_60) {
    FUN_140004184(local_78,local_60 + 1,1);
  }
  lVar8 = param_1[6];
  if (lVar8 == 0) {
    FUN_1400999a8("Ham forgot to add the png!");
  }
  else if (*(int *)(lVar8 + 0x80) == 1) {
    FUN_140080d10(lVar8,0);
    FUN_1400824f4(param_1[6],0x20,0x20);
  }
  local_98[0] = local_b8;
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_b8,"game/fire.rttex",0xf);
  uVar5 = FUN_1400a6e18();
  uVar5 = FUN_1400a5b5c(uVar5,&local_78,local_b8);
  uVar7 = FUN_140008a6c();
  uVar5 = FUN_14006970c(uVar7,uVar5,0);
  param_1[7] = uVar5;
  if (0xf < local_60) {
    FUN_140004184(local_78,local_60 + 1,1);
  }
  if (param_1[7] == 0) {
    FUN_1400999a8("Ham forgot to add the png!");
  }
  else {
    DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
    if (*(int *)(param_1[7] + 0x80) == 1) {
      FUN_140080d10(param_1[7],0);
      FUN_1400824f4(param_1[7],0x20,0x20);
      *(undefined4 *)(param_1[7] + 0x3c) = 1;
    }
  }
  local_98[0] = local_b8;
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_b8,"game/darkbluewater.rttex",0x18);
  uVar5 = FUN_1400a6e18();
  uVar5 = FUN_1400a5b5c(uVar5,&local_78,local_b8);
  uVar7 = FUN_140008a6c();
  uVar5 = FUN_14006970c(uVar7,uVar5,0);
  param_1[8] = uVar5;
  if (0xf < local_60) {
    FUN_140004184(local_78,local_60 + 1,1);
  }
  lVar8 = param_1[8];
  if (lVar8 == 0) {
    FUN_1400999a8("Ham forgot to add the png!");
  }
  else if (*(int *)(lVar8 + 0x80) == 1) {
    FUN_140080d10(lVar8,0);
    FUN_1400824f4(param_1[8],0x20,0x20);
  }
  local_98[0] = local_b8;
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_b8,"game/greenwater.rttex",0x15);
  uVar5 = FUN_1400a6e18();
  uVar5 = FUN_1400a5b5c(uVar5,&local_78,local_b8);
  uVar7 = FUN_140008a6c();
  uVar5 = FUN_14006970c(uVar7,uVar5,0);
  param_1[9] = uVar5;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_78);
  lVar8 = param_1[9];
  if (lVar8 == 0) {
    FUN_1400999a8("Ham forgot to add the png!");
  }
  else if (*(int *)(lVar8 + 0x80) == 1) {
    FUN_140080d10(lVar8,0);
    FUN_1400824f4(param_1[9],0x20,0x20);
  }
  local_98[0] = local_b8;
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_b8,"game/big_rainbow.rttex",0x16);
  uVar5 = FUN_1400a6e18();
  uVar5 = FUN_1400a5b5c(uVar5,&local_78,local_b8);
  uVar7 = FUN_140008a6c();
  uVar5 = FUN_14006970c(uVar7,uVar5,0);
  param_1[5] = uVar5;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_78);
  if (*(int *)(param_1[5] + 0x80) == 1) {
    FUN_140080d10(param_1[5],0);
    FUN_1400824f4(param_1[5],0x40,0x32);
  }
  local_98[0] = local_b8;
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_b8,"game/tiles_page1.rttex",0x16);
  uVar5 = FUN_1400a6e18();
  uVar5 = FUN_1400a5b5c(uVar5,&local_78,local_b8);
  uVar7 = FUN_140008a6c();
  uVar5 = FUN_14006970c(uVar7,uVar5,0);
  param_1[4] = uVar5;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_78);
  if (*(int *)(param_1[4] + 0x80) == 1) {
    FUN_140080d10(param_1[4],0);
    FUN_1400824f4(param_1[4],0x20,0x20);
  }
  local_98[0] = local_b8;
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_b8,"game/chem_col.rttex",0x13);
  uVar5 = FUN_1400a6e18();
  FUN_1400a5b5c(uVar5,&local_78);
  uVar5 = FUN_140008a6c();
  uVar5 = FUN_14006970c(uVar5);
  param_1[0x474] = uVar5;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_78);
  if (*(int *)(param_1[0x474] + 0x80) == 1) {
    FUN_140080d10(param_1[0x474],0);
    FUN_1400824f4(param_1[0x474]);
    DAT_14050be8c = DAT_14050be8c + 1;
  }
  local_98[0] = local_b8;
  local_a8 = 0;
  local_a0 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_b8,false,0);
  FUN_140004e60(local_b8,"game/lock_outline.rttex",0x17);
  uVar5 = FUN_1400a6e18();
  uVar5 = FUN_1400a5b5c(uVar5,&local_78,local_b8);
  uVar7 = FUN_140008a6c();
  uVar5 = FUN_14006970c(uVar7,uVar5,0);
  param_1[3] = uVar5;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_78);
  FUN_140080d10(param_1[3],0);
  FUN_1400824b0(param_1[3]);
  local_98[0] = local_b8;
  local_a8 = 0;
  local_a0 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_b8,false,0);
  FUN_140004e60(local_b8,"game/pickup_box.rttex",0x15);
  uVar5 = FUN_1400a6e18();
  uVar5 = FUN_1400a5b5c(uVar5,&local_78,local_b8);
  uVar7 = FUN_140008a6c();
  uVar5 = FUN_14006970c(uVar7,uVar5,0);
  param_1[0x1e] = uVar5;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_78);
  FUN_140080d10(param_1[0x1e],0);
  if (DAT_14050be90 < 68.2544) {
    DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
  }
  FUN_1400824f4(param_1[0x1e]);
  local_98[0] = local_b8;
  local_a8 = 0;
  local_a0 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_b8,false,0);
  FUN_140004e60(local_b8,"game/selk.rttex",0xf);
  uVar5 = FUN_1400a6e18();
  uVar5 = FUN_1400a5b5c(uVar5,&local_78,local_b8);
  uVar7 = FUN_140008a6c();
  uVar5 = FUN_14006970c(uVar7,uVar5,0);
  param_1[0x1f] = uVar5;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_78);
  FUN_140080d10(param_1[0x1f],0);
  FUN_1400824f4(param_1[0x1f],0x20,0x20);
  *(undefined4 *)(param_1 + 0x24) = 0;
  FUN_1400a8798(param_1 + 0x2d);
  *(undefined1 *)((longlong)param_1 + 0x13c5) = 1;
  *(undefined1 *)(param_1 + 0x4ab) = 0;
  *(undefined2 *)(param_1 + 0x4ae) = 0;
  if (DAT_14050be90 < 177.608) {
    DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
  }
  local_78 = std::_Func_impl<<lambda_825334258fd85323584d4b2bf0000f9b>,std::allocator<int>,bool>::
             vftable;
  local_40 = &local_78;
  local_70 = param_1;
  uVar5 = FUN_140298680();
  local_c8 = &local_78;
  uVar5 = FUN_140298b1c(uVar5,local_98,300,1);
  FUN_1400f0958(param_1 + 0x484,uVar5);
  FUN_1401faec0(local_98);
  if (local_40 != (undefined ***)0x0) {
    (*(code *)(*local_40)[4])
              (local_40,CONCAT71((int7)((ulonglong)&local_78 >> 8),local_40 != &local_78));
  }
  local_78 = std::_Func_impl<<lambda_998e398ec7361e07338d4b3f8873d522>,std::allocator<int>,bool>::
             vftable;
  local_40 = &local_78;
  local_70 = param_1;
  uVar5 = FUN_140298680();
  local_c8 = &local_78;
  uVar5 = FUN_140298b1c(uVar5,local_98,400,1);
  FUN_1400f0958(param_1 + 0x4a4,uVar5);
  FUN_1401faec0(local_98);
  if (local_40 != (undefined ***)0x0) {
    (*(code *)(*local_40)[4])
              (local_40,CONCAT71((int7)((ulonglong)&local_78 >> 8),local_40 != &local_78));
  }
  local_78 = std::_Func_impl<<lambda_eed294730916551f0aea450b98ea4db2>,std::allocator<int>,bool>::
             vftable;
  local_40 = &local_78;
  local_70 = param_1;
  uVar5 = FUN_140298680();
  local_c8 = &local_78;
  uVar5 = FUN_140298b1c(uVar5,local_98,500,1);
  FUN_1400f0958(param_1 + 0x49b,uVar5);
  FUN_1401faec0(local_98);
  if (local_40 != (undefined ***)0x0) {
    (*(code *)(*local_40)[4])(local_40,local_40 != &local_78);
  }
  return param_1;
}
