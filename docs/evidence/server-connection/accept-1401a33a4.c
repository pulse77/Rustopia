
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401a33a4(longlong param_1)

{
  longlong lVar1;
  int *piVar2;
  undefined4 *puVar3;
  undefined8 uVar4;
  undefined1 auStack_498 [32];
  undefined4 local_478;
  undefined4 local_468;
  undefined4 uStack_464;
  undefined4 uStack_460;
  longlong local_458;
  undefined1 local_450 [32];
  undefined8 local_430;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_428;
  undefined7 uStack_427;
  undefined8 local_418;
  ulonglong local_410;
  undefined1 local_408 [64];
  undefined4 local_3c8 [4];
  undefined4 local_3b8;
  undefined4 local_3b4;
  undefined1 local_3a8;
  undefined8 local_398;
  undefined8 local_390;
  undefined8 local_388;
  undefined1 local_378 [56];
  undefined1 local_340 [56];
  undefined1 local_308 [56];
  undefined1 local_2d0 [56];
  undefined1 local_298 [56];
  undefined1 local_260 [56];
  undefined1 local_228 [56];
  undefined1 local_1f0 [56];
  undefined1 local_1b8 [56];
  undefined1 local_180 [56];
  undefined1 local_148 [56];
  undefined1 local_110 [56];
  undefined1 local_d8 [56];
  undefined1 local_a0 [56];
  undefined1 local_68 [56];
  ulonglong local_30;

  local_430 = 0xfffffffffffffffe;
  local_30 = DAT_1403fff60 ^ (ulonglong)auStack_498;
  FUN_140019f58();
  DAT_14040b380 = DAT_14040b380 + 4.0;
  FUN_1402a3c50(param_1 + 0x188);
  DAT_14040b380 = DAT_14040b380 + 143252.0;
  local_410 = 0xf;
  local_418 = 0;
  local_428 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_428,"pos2d",5);
  piVar2 = (int *)FUN_14006a64c(*(longlong *)(param_1 + 0x40) + 0x88,&local_428);
  if (*piVar2 == 0) {
    *piVar2 = 3;
    piVar2[4] = 0;
    piVar2[5] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x120) = piVar2 + 4;
  if (0xf < local_410) {
    FUN_140004184(CONCAT71(uStack_427,local_428),local_410 + 1,1);
  }
  local_410 = 0xf;
  local_418 = 0;
  local_428 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_428,"scale2d",7);
  local_390 = 0xf;
  local_398 = 0;
  local_3a8 = 0;
  local_388 = 0;
  local_3c8[0] = 3;
  local_3b8 = 0x3f800000;
  local_3b4 = 0x3f800000;
  piVar2 = (int *)FUN_14006a704(*(longlong *)(param_1 + 0x40) + 0x88,&local_428,local_3c8);
  if (*piVar2 == 0) {
    *piVar2 = 3;
    piVar2[4] = 0;
    piVar2[5] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x138) = piVar2 + 4;
  FUN_1400983f0(local_3c8);
  if (0xf < local_410) {
    FUN_140004184(CONCAT71(uStack_427,local_428),local_410 + 1,1);
  }
  DAT_14040b37c = DAT_14040b37c + 0x57;
  puVar3 = (undefined4 *)FUN_1400900d4(&local_468);
  local_390 = 0xf;
  local_398 = 0;
  local_3a8 = 0;
  local_388 = 0;
  local_3c8[0] = 3;
  local_3b8 = *puVar3;
  local_3b4 = puVar3[1];
  local_410 = 0xf;
  local_418 = 0;
  local_428 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_428,"size2d",6);
  piVar2 = (int *)FUN_14006a704(*(longlong *)(param_1 + 0x40) + 0x88,&local_428,local_3c8);
  if (*piVar2 == 0) {
    *piVar2 = 3;
    piVar2[4] = 0;
    piVar2[5] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x140) = piVar2 + 4;
  if (0xf < local_410) {
    FUN_140004184(CONCAT71(uStack_427,local_428),local_410 + 1,1);
  }
  local_410 = 0xf;
  local_418 = 0;
  local_428 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_1400983f0(local_3c8);
  local_468 = 0x401ab92c;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  local_410 = 0xf;
  local_418 = 0;
  local_428 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_428,"OnRender",8);
  uVar4 = FUN_14006a564(*(longlong *)(param_1 + 0x40) + 0x88,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401aba60;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  local_410 = 0xf;
  local_418 = 0;
  local_428 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_428,"OnUpdate",8);
  uVar4 = FUN_14006a564(*(longlong *)(param_1 + 0x40) + 0x88,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401abd80;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  local_410 = 0xf;
  local_418 = 0;
  local_428 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_428,"OnReconnect",0xb);
  lVar1 = param_1 + 0x48;
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401ac03c;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  local_410 = 0xf;
  local_418 = 0;
  local_428 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_428,"OnSpawn",7);
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401a5630;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  local_410 = 0xf;
  local_418 = 0;
  local_428 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_428,"OnRemove",8);
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401adad8;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408);
  _local_468 = CONCAT44(uStack_464,1);
  local_418 = 0;
  local_410 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_428,false,0);
  FUN_140004e60(&local_428,"OnRequestWorldSelectMenu",0x18);
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401ac620;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408);
  _local_468 = CONCAT44(uStack_464,1);
  local_418 = 0;
  local_410 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_428,false,0);
  FUN_140004e60(&local_428,"OnConsoleMessage",0x10);
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401aca18;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408);
  _local_468 = CONCAT44(uStack_464,1);
  local_418 = 0;
  local_410 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_428,false,0);
  FUN_140004e60(&local_428,"OnSDBroadcast",0xd);
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401ad2ec;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnTalkBubble");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  if (DAT_14040b380 < 68.5885) {
    DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
  }
  local_468 = 0x401af270;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnTextOverlay");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401ad648;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnDialogRequest");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401aeb6c;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnStoreRequest");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401aed8c;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            (&local_428,"OnStorePurchaseResult");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401a9168;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnZoomCamera");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401ad9ac;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnPinchMod");
  uVar4 = FUN_14006a564(*(longlong *)(param_1 + 0x40) + 0x88,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401aee3c;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnHelpRequest");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401aefd8;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            (&local_428,"OnCommunityHubRequest");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  DAT_14040b37c = DAT_14040b37c + 0x21;
  local_468 = 0x401af0d0;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnUbiclubRequest");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401adbd8;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnFailedToEnterWorld")
  ;
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401adbec;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"SetHasGrowID");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  DAT_14040b380 = DAT_14040b380 + 5.0;
  local_468 = 0x401ade48;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"SetHasAccountSecured")
  ;
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401ade94;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"GrowIDChanged");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401adfd8;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_378,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            (&local_428,"OnSuperMainStartAcceptLogonHrdxs47254722215a");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_378);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_378);
  local_468 = 0x401ae650;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_340,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnSetBux");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_340);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_340);
  local_468 = 0x401af6a4;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_308,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnParticleEffect");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_308);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_308);
  local_468 = 0x401af7fc;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_2d0,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnParticleEffectV2");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_2d0);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_2d0);
  local_468 = 0x401afd90;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_298,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnItemEffect");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_298);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_298);
  local_468 = 0x401af954;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_260,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnAddNotification");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_260);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_260);
  DAT_14040b37c = DAT_14040b37c + 2;
  local_468 = 0x401aac20;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_228,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnStartTrade");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_228);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_228);
  local_468 = 0x401aad38;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_1f0,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnForceTradeEnd");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_1f0);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_1f0);
  local_468 = 0x401b01d4;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_1b8,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnTradeStatus");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_1b8);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_1b8);
  DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
  local_468 = 0x401b0310;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_180,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            (&local_428,"OnDisableRemoveIAPScreen");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_180);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_180);
  local_468 = 0x401b031c;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_148,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnSendToServer");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_148);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_148);
  local_468 = 0x401b031c;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_110,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnSendToCaptcha");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_110);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_110);
  local_468 = 0x401b0da0;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_d8,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnToggleBetaMode");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_d8);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_d8);
  local_468 = 0x401b0f94;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_a0,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnSetBetaMode");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_a0);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_a0);
  if (DAT_14040b380 < 1.06681) {
    DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
  }
  local_468 = 0x401b12d0;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_a0,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnSetBetaSilent");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_a0);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_a0);
  local_468 = 0x401b1194;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_d8,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            (&local_428,"OnSendIAPConfirmation");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_d8);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_d8);
  local_468 = 0x401b11dc;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_110,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnSetBaseWeather");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_110);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_110);
  local_468 = 0x401b1350;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_148,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnSetCurrentWeather");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_148);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_148);
  local_468 = 0x401aaeb8;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_180,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnRestorePurchases");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_180);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_180);
  DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
  local_468 = 0x401b0a74;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_1b8,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnRedirectServer");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_1b8);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_1b8);
  local_468 = 0x401b3fe4;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_1f0,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnPlanterActivated");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_1f0);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_1f0);
  local_468 = 0x401b4094;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_228,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            (&local_428,"OnMagicCompassTrackingItemIDChanged");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_228);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_228);
  local_468 = 0x401b3edc;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_260,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            (&local_428,"OnEmoticonDataChanged");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_260);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_260);
  local_468 = 0x401b40f4;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_298,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            (&local_428,"OnPaw2018SkinColor1Changed");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_298);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_298);
  local_468 = 0x401b4148;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_2d0,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            (&local_428,"OnPaw2018SkinColor2Changed");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_2d0);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_2d0);
  local_468 = 0x401b41b4;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_308,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            (&local_428,"OnSetRoleSkinsAndTitles");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_308);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_308);
  local_468 = 0x401b4330;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_340,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            (&local_428,"OnAchievementCompleted");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_340);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_340);
  local_468 = 0x401b437c;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_378,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            (&local_428,"OnOverrideGDPRFromServer");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_378);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_378);
  DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
  local_468 = 0x401ad8f8;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_408,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"onShowCaptcha");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_408);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_408);
  local_468 = 0x401af264;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_68,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428,"OnCaptchaFailed");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_68);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_68);
  local_468 = 0x401af07c;
  uStack_464 = 1;
  uStack_460 = 0;
  local_458 = param_1;
  FUN_1401b4ecc(local_3c8,&local_468);
  _local_468 = CONCAT44(uStack_464,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            (&local_428,"OnClashEventIsActiveChanged");
  uVar4 = FUN_14006a564(lVar1,&local_428);
  local_478 = 0;
  FUN_1400152b4(uVar4,local_450,&local_468,local_3c8);
  FUN_140082dac(local_450);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_428);
  FUN_140012d98(local_3c8);
  return;
}
