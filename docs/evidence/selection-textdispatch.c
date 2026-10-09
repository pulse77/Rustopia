
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401a5bfc(undefined8 param_1,undefined8 param_2)

{
  basic_string<char,std::char_traits<char>,std::allocator<char>_> bVar1;
  longlong lVar2;
  ulonglong uVar3;
  char cVar4;
  int iVar5;
  undefined4 uVar6;
  undefined8 uVar7;
  longlong *plVar8;
  undefined8 uVar9;
  undefined8 uVar10;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar11;
  longlong lVar12;
  size_t sVar13;
  undefined1 auStack_5b8 [32];
  undefined1 *local_598;
  undefined4 local_590;
  undefined8 local_588;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_580;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_578;
  undefined1 *local_570;
  undefined8 local_568;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_560 [72];
  undefined1 local_518 [72];
  undefined1 local_4d0 [72];
  undefined1 local_488 [72];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_440;
  undefined7 uStack_43f;
  ulonglong local_430;
  ulonglong local_428;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_420 [16];
  undefined8 local_410;
  undefined8 local_408;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_400;
  undefined7 uStack_3ff;
  undefined8 local_3f0;
  ulonglong local_3e8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_3e0;
  undefined7 uStack_3df;
  ulonglong local_3d0;
  ulonglong local_3c8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_3c0 [16];
  undefined8 local_3b0;
  undefined8 local_3a8;
  undefined1 local_398 [432];
  undefined1 local_1e8 [432];
  ulonglong local_38;

  local_568 = 0xfffffffffffffffe;
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_5b8;
  local_3c8 = 0xf;
  local_3d0 = 0;
  local_3e0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  local_598 = (undefined1 *)((ulonglong)local_598 & 0xffffffffffffff00);
  cVar4 = FUN_140285424(param_2,"action|",&local_3e0,1);
  uVar3 = local_3d0;
  if (cVar4 == '\0') {
    FUN_140006740("bad net game message");
    goto LAB_1401a6678;
  }
  pbVar11 = &local_3e0;
  if (0xf < local_3c8) {
    pbVar11 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT71(uStack_3df,local_3e0);
  }
  sVar13 = 3;
  if (local_3d0 < 3) {
    sVar13 = local_3d0;
  }
  if (((sVar13 == 0) || (iVar5 = memcmp(pbVar11,&DAT_14034a204,sVar13), iVar5 == 0)) && (uVar3 == 3)
     ) {
    local_428 = 0xf;
    local_430 = 0;
    local_440 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    local_598 = (undefined1 *)((ulonglong)local_598 & 0xffffffffffffff00);
    FUN_140285424(param_2,&DAT_14034aa50,&local_440,1);
    local_588 = local_420;
    local_408 = 0xf;
    local_410 = 0;
    local_420[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    lVar12 = -1;
    FUN_140004d38(local_420,&local_440,0,0xffffffffffffffff);
    uVar7 = FUN_140038b88();
    uVar7 = FUN_140086c78(uVar7,&local_400,local_420,0);
    FID_conflict_operator_(&local_440,uVar7);
    if (0xf < local_3e8) {
      FUN_140004184(CONCAT71(uStack_3ff,local_400),local_3e8 + 1,1);
    }
    pbVar11 = &local_440;
    if (0xf < local_428) {
      pbVar11 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT71(uStack_43f,local_440);
    }
    local_408 = 0xf;
    local_410 = 0;
    local_420[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    bVar1 = *pbVar11;
    lVar2 = 0;
    while (bVar1 != (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0) {
      lVar12 = lVar12 + 1;
      lVar2 = lVar12;
      bVar1 = pbVar11[lVar12];
    }
    FUN_140004e60(local_420,pbVar11,lVar2);
    FUN_14020a198(local_420);
    DAT_14040b380 = DAT_14040b380 + 8.0;
  }
  else {
    pbVar11 = &local_3e0;
    if (0xf < local_3c8) {
      pbVar11 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT71(uStack_3df,local_3e0);
    }
    sVar13 = 10;
    if (uVar3 < 10) {
      sVar13 = uVar3;
    }
    if (((sVar13 != 0) && (iVar5 = memcmp(pbVar11,"play_music",sVar13), iVar5 != 0)) ||
       (uVar3 != 10)) {
      cVar4 = FUN_1401b4fbc(&local_3e0,"play_sfx");
      if (cVar4 == '\0') {
        cVar4 = FUN_1401b4fbc(&local_3e0,"add_notification");
        if (cVar4 == '\0') {
          cVar4 = FUN_1401b4fbc(&local_3e0,"logoff");
          if (cVar4 != '\0') {
            lVar12 = FUN_1400a6e88();
            FUN_140070a7c(*(undefined8 *)(lVar12 + 0xe8),0);
            goto LAB_1401a6678;
          }
          cVar4 = FUN_1401b4fbc(&local_3e0,"logon_fail");
          if (cVar4 != '\0') {
            lVar12 = FUN_1400a6e18();
            if (*(int *)(*(longlong *)(lVar12 + 0x1010) + 0x150) == 0) {
              lVar12 = FUN_1400a6e18();
              FUN_1401c5ae4(*(undefined8 *)(lVar12 + 0x1010));
              DAT_14040b380 = DAT_14040b380 + 3.0;
            }
            else {
              lVar12 = FUN_1400a6e18();
              FUN_1401c87c8(*(undefined8 *)(lVar12 + 0x1010),0);
            }
            goto LAB_1401a6678;
          }
          cVar4 = FUN_1401b4fbc(&local_3e0);
          if (cVar4 == '\0') {
            cVar4 = FUN_1401b4fbc(&local_3e0);
            if (cVar4 == '\0') goto LAB_1401a6678;
            local_430 = 0;
            local_428 = 0;
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                      (&local_440,false,0);
            local_598 = (undefined1 *)((ulonglong)local_598 & 0xffffffffffffff00);
            FUN_140285424(param_2,"available|",&local_440,1);
            local_3b0 = 0;
            local_3a8 = 0;
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                      (local_3c0,false,0);
            if (DAT_14040b380 < 142.378) {
              DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
            }
            local_598 = (undefined1 *)((ulonglong)local_598 & 0xffffffffffffff00);
            FUN_140285424(param_2,"world_name|",local_3c0,1);
            local_3f0 = 0;
            local_3e8 = 0;
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                      (&local_400,false,0);
            FUN_140004d38(&local_400,local_3c0,0,0xffffffffffffffff);
            pbVar11 = &local_440;
            if (0xf < local_428) {
              pbVar11 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                        CONCAT71(uStack_43f,local_440);
            }
            iVar5 = FID_conflict_atoi((char *)pbVar11);
            FUN_140232808(&local_400,iVar5);
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_3c0);
          }
          else {
            local_430 = 0;
            local_428 = 0;
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                      (&local_440,false,0);
            local_598 = (undefined1 *)((ulonglong)local_598 & 0xffffffffffffff00);
            FUN_140285424(param_2,&DAT_14034aba0,&local_440,1);
            local_410 = 0;
            local_408 = 0;
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                      (local_420,false,0);
            local_598 = (undefined1 *)((ulonglong)local_598 & 0xffffffffffffff00);
            FUN_140285424(param_2,"label|",local_420,1);
            local_580 = &local_400;
            local_3f0 = 0;
            local_3e8 = 0;
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                      (&local_400,false,0);
            FUN_140004d38(&local_400,local_420,0,0xffffffffffffffff);
            local_3b0 = 0;
            local_3a8 = 0;
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                      (local_3c0,false,0);
            FUN_140004d38(local_3c0,&local_440,0,0xffffffffffffffff);
            FUN_1402c569c(local_3c0,&local_400);
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_420);
          }
          goto LAB_1401a666e;
        }
        DAT_14040b37c = DAT_14040b37c + 1;
        local_3e8 = 0xf;
        local_3f0 = 0;
        local_400 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        local_598 = (undefined1 *)((ulonglong)local_598 & 0xffffffffffffff00);
        FUN_140285424(param_2,"imageFile|",&local_400,1);
        local_428 = 0xf;
        local_430 = 0;
        local_440 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        DAT_14040b380 = DAT_14040b380 + 151420.0;
        local_598 = (undefined1 *)((ulonglong)local_598 & 0xffffffffffffff00);
        FUN_140285424(param_2,&DAT_14034ab04,&local_440,1);
        DAT_14040b380 = DAT_14040b380 + 233184.0;
        local_3b0 = 0;
        local_3a8 = 0;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                  (local_3c0,false,0);
        local_598 = (undefined1 *)((ulonglong)local_598 & 0xffffffffffffff00);
        FUN_140285424(param_2,"audioFile|",local_3c0,1);
        local_588 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                    ((ulonglong)local_588._4_4_ << 0x20);
        DAT_14040b37c = DAT_14040b37c + 0x4d;
        FUN_140285104(param_2,"delayMS|",&local_588);
        local_578 = local_560;
        local_570 = local_518;
        uVar7 = FUN_1400315fc(local_560,local_3c0);
        uVar9 = FUN_1400315fc(local_518,&local_440);
        uVar10 = FUN_1400315fc(local_4d0,&local_400);
        FUN_140035310(local_398,uVar10,uVar9,uVar7);
        DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
        local_410 = 0;
        local_408 = 0;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                  (local_420,false,0);
        FUN_140004e60(local_420,"OnAddNotification",0x11);
        uVar6 = FUN_1400068b8();
        uVar7 = FUN_1400a2098();
        local_598 = local_398;
        local_590 = uVar6;
        FUN_140067acc(uVar7,param_1,(ulonglong)local_588 & 0xffffffff,local_420);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_420);
        uVar7 = FUN_1400315fc(local_488,&local_440);
        uVar7 = FUN_14000a524(local_1e8,uVar7);
        FUN_1401b57d8(local_398,uVar7);
        _eh_vector_destructor_iterator_(local_1e8,0x48,6,FUN_1400983f0);
        local_410 = 0;
        local_408 = 0;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                  (local_420,false,0);
        FUN_140004e60(local_420,"OnAddLog",8);
        uVar6 = FUN_1400068b8();
        iVar5 = (int)local_588;
        uVar7 = FUN_1400a2098();
        local_598 = local_398;
        local_590 = uVar6;
        FUN_140067acc(uVar7,param_1,iVar5 + 1000,local_420);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_420);
        _eh_vector_destructor_iterator_(local_398,0x48,6,FUN_1400983f0);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_3c0);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_440);
        pbVar11 = &local_400;
      }
      else {
        local_428 = 0xf;
        local_430 = 0;
        local_440 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
        local_598 = (undefined1 *)((ulonglong)local_598 & 0xffffffffffffff00);
        FUN_140285424(param_2,"file|",&local_440,1);
        FUN_140285104(param_2,"delayMS|",&local_588);
        local_578 = local_420;
        local_408 = 0xf;
        local_410 = 0;
        local_420[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004d38(local_420,&local_440,0,0xffffffffffffffff);
        uVar7 = FUN_1400a2098();
        local_598 = (undefined1 *)CONCAT44(local_598._4_4_,1);
        FUN_140067458(uVar7,0xd,local_420,(ulonglong)local_588 & 0xffffffff);
LAB_1401a666e:
        pbVar11 = &local_440;
      }
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(pbVar11);
      goto LAB_1401a6678;
    }
    local_428 = 0xf;
    local_430 = 0;
    local_440 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    local_598 = (undefined1 *)((ulonglong)local_598 & 0xffffffffffffff00);
    FUN_140285424(param_2,"file|",&local_440,1);
    local_588 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                ((ulonglong)local_588 & 0xffffffff00000000);
    FUN_140285104(param_2,"delayMS|",&local_588);
    uVar3 = local_430;
    pbVar11 = &local_440;
    if (0xf < local_428) {
      pbVar11 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT71(uStack_43f,local_440);
    }
    sVar13 = 4;
    if (local_430 < 4) {
      sVar13 = local_430;
    }
    if (((sVar13 == 0) || (iVar5 = memcmp(pbVar11,&DAT_14034aab4,sVar13), iVar5 == 0)) &&
       (uVar3 == 4)) {
      DAT_14040b380 = DAT_14040b380 + 47652.4;
      uVar7 = FUN_1400a6e70();
      FUN_1401aa8b0(uVar7,0);
      plVar8 = (longlong *)FUN_1400a20b8();
      (**(code **)(*plVar8 + 0x48))(plVar8);
    }
    else {
      local_578 = local_420;
      local_408 = 0xf;
      local_410 = 0;
      local_420[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004d38(local_420,&local_440,0,0xffffffffffffffff);
      uVar7 = FUN_1400a2098();
      local_598 = (undefined1 *)CONCAT44(local_598._4_4_,1);
      FUN_140067458(uVar7,0x12,local_420,(ulonglong)local_588 & 0xffffffff);
    }
  }
  if (0xf < local_428) {
    FUN_140004184(CONCAT71(uStack_43f,local_440),local_428 + 1,1);
  }
LAB_1401a6678:
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_3e0);
  return;
}
