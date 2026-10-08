
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1402c3c54(void)

{
  longlong lVar1;
  int iVar2;
  undefined8 uVar3;
  undefined8 uVar4;
  undefined8 uVar5;
  longlong lVar6;
  longlong lVar7;
  undefined8 *puVar8;
  char *pcVar9;
  undefined4 uVar10;
  undefined4 uVar11;
  undefined4 uVar12;
  undefined1 auStackY_748 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_708;
  undefined4 local_700;
  undefined4 local_6fc;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_6f8;
  undefined4 local_6f0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_6e8 [16];
  undefined8 local_6d8;
  undefined8 local_6d0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_6c8 [16];
  undefined8 local_6b8;
  undefined8 local_6b0;
  undefined8 local_6a8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_6a0;
  undefined7 uStack_69f;
  undefined8 local_690;
  ulonglong local_688;
  undefined8 local_680 [2];
  undefined8 local_670;
  ulonglong local_668;
  undefined1 local_660;
  undefined7 uStack_65f;
  undefined8 local_650;
  ulonglong local_648;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_640 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_620 [16];
  undefined8 local_610;
  undefined8 local_608;
  undefined1 local_600 [72];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_5b8 [80];
  undefined1 local_568 [72];
  undefined1 local_520 [360];
  undefined1 local_3b8 [72];
  undefined4 local_370;
  undefined4 local_360;
  longlong local_330;
  undefined1 local_328 [288];
  undefined1 local_208 [104];
  undefined1 local_1a0 [328];
  ulonglong local_58;

  local_6a8 = 0xfffffffffffffffe;
  local_58 = DAT_1403fff60 ^ (ulonglong)auStackY_748;
  DAT_14050bea8 = DAT_14050bea8 + -849.809;
  FUN_14023166c();
  FUN_14020a4d8();
  DAT_14050bea8 = DAT_14050bea8 + 8.0;
  uVar5 = 0;
  if (DAT_14050be98 == '\0') {
    _DAT_14050bea4 = _DAT_14050bea4 + 1;
    pcVar9 = "Getting `wserver address``...";
  }
  else {
    pcVar9 = "Getting `wserver address`` (using alternate) ...";
  }
  FUN_14020a070(pcVar9);
  local_648 = 0xf;
  local_650 = 0;
  local_660 = 0;
  FUN_140004e60(&local_660,"InitConnection",0xe);
  uVar3 = FUN_140008a50();
  FUN_14001de9c(uVar3,&local_660,1);
  if (0xf < local_648) {
    FUN_140004184(CONCAT71(uStack_65f,local_660),local_648 + 1,1);
  }
  DAT_14050bea8 = DAT_14050bea8 + 91386.9;
  uVar3 = FUN_1400a6e70();
  FUN_1401a5abc(uVar3,1);
  local_708 = local_6e8;
  local_6f8 = local_6c8;
  local_648 = 0xf;
  local_650 = 0;
  local_660 = 0;
  FUN_140004e60(&local_660,&DAT_14036f924,3);
  local_6d0 = 0xf;
  local_6d8 = 0;
  local_6e8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_6e8,"interface/large/generic_menu.rttex",0x22);
  local_6b0 = 0xf;
  local_6b8 = 0;
  local_6c8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_6c8,"InitConnection",0xe);
  uVar3 = FUN_140008a50();
  uVar3 = FUN_14001dc6c(uVar3,&local_660);
  uVar3 = FUN_140021458(uVar3,local_6c8,local_6e8);
  if (0xf < local_648) {
    FUN_140004184(CONCAT71(uStack_65f,local_660),local_648 + 1,1);
  }
  local_648 = 0xf;
  local_650 = 0;
  local_660 = 0;
  uVar4 = FUN_1400900d4(&local_6f8);
  FUN_14002d574(uVar3,uVar4,0,0);
  local_6f8 = operator_new(0x288);
  if (local_6f8 != (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0) {
    uVar5 = FUN_14003424c(local_6f8);
  }
  lVar6 = FUN_14001e3b0(uVar3,uVar5);
  _eh_vector_constructor_iterator_
            (local_568,0x48,6,(_func_void_void_ptr *)&LAB_14000a508,FUN_1400983f0);
  local_688 = 0xf;
  local_690 = 0;
  local_6a0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_6a0,"version",7);
  FUN_1400985f0(local_568,&local_6a0);
  if (0xf < local_688) {
    FUN_140004184(CONCAT71(uStack_69f,local_6a0),local_688 + 1,1);
  }
  uVar5 = FUN_1400a6e18();
  uVar10 = FUN_1400a44d8(uVar5);
  uVar5 = FUN_140068de8(local_680,uVar10);
  FUN_1400985f0(local_520,uVar5);
  if (0xf < local_668) {
    FUN_140004184(local_680[0],local_668 + 1,1);
  }
  DAT_14050bea8 = DAT_14050bea8 + 6.0;
  local_688 = 0xf;
  local_690 = 0;
  local_6a0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_6a0,"AddPostData",0xb);
  lVar1 = lVar6 + 0x48;
  uVar5 = FUN_14006a564(lVar1,&local_6a0);
  FUN_14000b160(uVar5,local_568);
  if (0xf < local_688) {
    FUN_140004184(CONCAT71(uStack_69f,local_6a0),local_688 + 1,1);
  }
  local_688 = 0xf;
  local_690 = 0;
  local_6a0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_6a0,"platform",8);
  FUN_1400985f0(local_568,&local_6a0);
  if (0xf < local_688) {
    FUN_140004184(CONCAT71(uStack_69f,local_6a0),local_688 + 1,1);
  }
  uVar10 = FUN_140078ae0();
  uVar5 = FUN_1401c946c(local_680,uVar10);
  FUN_1400985f0(local_520,uVar5);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_680);
  local_688 = 0xf;
  local_690 = 0;
  local_6a0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_6a0,"AddPostData",0xb);
  uVar5 = FUN_14006a564(lVar1,&local_6a0);
  FUN_14000b160(uVar5,local_568);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_6a0);
  local_688 = 0xf;
  local_690 = 0;
  local_6a0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_6a0,"protocol",8);
  FUN_1400985f0(local_568,&local_6a0);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_6a0);
  DAT_14050bea8 = DAT_14050bea8 + 224623.0;
  uVar5 = FUN_140031558(local_680,0x3f);
  FUN_1400985f0(local_520,uVar5);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_680);
  local_688 = 0xf;
  local_690 = 0;
  local_6a0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_6a0,"AddPostData",0xb);
  uVar5 = FUN_14006a564(lVar1,&local_6a0);
  FUN_14000b160(uVar5,local_568);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_6a0);
  _eh_vector_constructor_iterator_
            (local_3b8,0x48,6,(_func_void_void_ptr *)&LAB_14000a508,FUN_1400983f0);
  local_608 = 0xf;
  local_610 = 0;
  local_620[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  _DAT_14050bea4 = _DAT_14050bea4 + 0x80;
  uVar5 = FUN_1400a6e18();
  FUN_1400a4884(uVar5,local_620);
  if (DAT_14050be98 != '\0') {
    FUN_140004e60(local_620,"growtopia2.com");
  }
  uVar5 = FUN_1400a6e18();
  lVar7 = FUN_1402c68dc(uVar5);
  lVar7 = *(longlong *)(lVar7 + 0x10);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_680);
  if (lVar7 == 0) {
    FUN_1400985f0(local_3b8);
    local_370 = 5;
    local_360 = local_6f0;
    if (local_330 != 0) {
      FUN_14000b018();
    }
    local_670 = 0;
    local_668 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_680,false,0)
    ;
    FUN_140004e60(local_680,"growtopia/server_data.php",0x19);
    FUN_1400985f0(local_328,local_680);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_680);
    _DAT_14050bea4 = _DAT_14050bea4 - ((int)DAT_14050be99 + (int)DAT_14050bea8);
    local_708 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_1402c4f70;
    FUN_14003132c(local_600,&local_708);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    basic_string<char,std::char_traits<char>,std::allocator<char>_>
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_680,
               "OnError");
    uVar5 = FUN_14006a564(lVar1,local_680);
    FUN_14003175c(uVar5,local_640,local_600,0);
    FUN_140082dac(local_640);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_680);
    FUN_140012d98(local_600);
    local_708 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_1402c5d04;
    FUN_14003132c(local_600,&local_708);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    basic_string<char,std::char_traits<char>,std::allocator<char>_>
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_680,
               "OnFinish");
    uVar5 = FUN_14006a564(lVar1,local_680);
    FUN_14003175c(uVar5,local_640,local_600,0);
    FUN_140082dac(local_640);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_680);
    FUN_140012d98(local_600);
    local_708 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_1402c6578;
    FUN_14003132c(local_600,&local_708);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    basic_string<char,std::char_traits<char>,std::allocator<char>_>
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_680,
               "OnStatusUpdate");
    uVar5 = FUN_14006a564(lVar1,local_680);
    FUN_14003175c(uVar5,local_640,local_600,0);
    FUN_140082dac(local_640);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_680);
    FUN_140012d98(local_600);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    basic_string<char,std::char_traits<char>,std::allocator<char>_>
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_680,"Init");
    FUN_1400068b8();
    uVar5 = FUN_1400a2098();
    FUN_140067acc(uVar5,lVar6,1000,local_680);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_680);
  }
  else {
    local_6f8 = local_5b8;
    local_690 = 0;
    local_688 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_6a0,false,0);
    FUN_140004e60(&local_6a0,"server|localhost\nport|16999\ntype|1\n",0x23);
    uVar5 = FUN_1400315fc(local_5b8,&local_6a0);
    uVar4 = FUN_1400352cc(local_600,lVar6);
    FUN_140031648(local_208,uVar4,uVar5);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_6a0);
    FUN_1400068b8();
    uVar5 = FUN_1400a2098();
    FUN_140067d5c(uVar5,FUN_1402c5d04,10,local_208);
    local_670 = 0;
    local_668 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_680,false,0)
    ;
    FUN_140004e60(local_680,"server override detected, faking .php load to",0x2d);
    puVar8 = (undefined8 *)FUN_140056bb0(local_640,local_680,local_1a0);
    if (0xf < (ulonglong)puVar8[3]) {
      puVar8 = (undefined8 *)*puVar8;
    }
    FUN_14020a070(puVar8);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_640);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_680);
    _eh_vector_destructor_iterator_(local_208,0x48,6,FUN_1400983f0);
  }
  local_700 = 1;
  local_6fc = 0x3f800000;
  uVar10 = FUN_1400910b0();
  DAT_14050bea8 = DAT_14050bea8 + 155045.0;
  FUN_1400302f0(&local_700,&local_6fc,0x41100000);
  iVar2 = FUN_1402d3d58();
  if (iVar2 % 100 == 0x49) {
    DAT_14050bea8 = DAT_14050bea8 + (float)(int)DAT_14050be99;
  }
  local_6f8 = local_640;
  local_708 = &local_6a0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_640,"Cancel");
  uVar5 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_6a0,"Cancel");
  uVar11 = FUN_1400910b0();
  uVar12 = FUN_1400910dc();
  lVar6 = FUN_140021288(uVar3,uVar5,uVar12,uVar11);
  local_708 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_1402c5aa4;
  FUN_14003132c(local_5b8,&local_708);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_680,
             "OnButtonSelected");
  uVar5 = FUN_14006a564(lVar6 + 0x88,local_680);
  FUN_14003175c(uVar5,local_600,local_5b8,0);
  FUN_140082dac(local_600);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_680);
  FUN_140012d98(local_5b8);
  FUN_14002a7c4(lVar6,local_700,local_6fc);
  FUN_14021eea0(lVar6,0xccb887ff,0xccb887ff,uVar10);
  FUN_1400300c8(lVar6,0x96);
  iVar2 = FUN_1402d3d58();
  if (iVar2 % 100 == 0x24) {
    DAT_14050bea8 = DAT_14050bea8 + (float)(int)DAT_14050be99;
  }
  FUN_14002dac4(lVar6,500000);
  _DAT_14050bea4 = _DAT_14050bea4 + 1;
  FUN_140024664(uVar3,1,500,0);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_620);
  _eh_vector_destructor_iterator_(local_3b8,0x48,6,FUN_1400983f0);
  _eh_vector_destructor_iterator_(local_568,0x48,6,FUN_1400983f0);
  return;
}
