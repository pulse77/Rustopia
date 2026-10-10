
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Type propagation algorithm not settling */

void FUN_1400e6dc8(longlong param_1,float param_2,float param_3,uint param_4,float param_5,
                  uint param_6,uint param_7,char param_8,char param_9)

{
  int *piVar1;
  longlong *plVar2;
  byte bVar3;
  bool bVar4;
  char cVar5;
  int iVar6;
  undefined4 uVar7;
  ulonglong uVar8;
  longlong lVar9;
  float *pfVar10;
  undefined8 uVar11;
  uint uVar12;
  uint uVar13;
  int iVar14;
  longlong *plVar15;
  float fVar16;
  float fVar17;
  float fVar18;
  float fVar19;
  float fVar20;
  undefined1 auStack_378 [32];
  undefined ***local_358;
  float *local_350;
  uint local_348;
  float local_340;
  uint local_338;
  undefined4 *local_330;
  char local_328;
  undefined1 local_320;
  uint local_318;
  char local_314;
  uint local_310;
  longlong *local_308;
  undefined1 local_300;
  float local_2fc;
  ulonglong local_2f8;
  float local_2f0;
  int local_2ec;
  float local_2e8 [2];
  longlong *local_2e0;
  ulonglong local_2d8;
  float local_2d0;
  longlong local_2c8;
  longlong local_2c0;
  longlong *plStack_2b8;
  undefined4 local_2b0;
  undefined4 local_2ac;
  undefined4 local_2a8;
  undefined4 local_2a4;
  undefined4 local_2a0;
  undefined4 local_29c;
  undefined4 local_290;
  undefined4 local_28c;
  float local_280;
  float local_27c;
  float local_270;
  float local_26c;
  undefined4 local_260;
  undefined4 local_25c;
  float local_250;
  float local_24c;
  float local_240;
  float local_23c;
  undefined4 local_230;
  undefined4 local_22c;
  float local_220;
  float local_21c;
  float local_210;
  float local_20c;
  undefined4 local_200;
  undefined4 local_1fc;
  float local_1f0;
  float local_1ec;
  float local_1e0;
  float local_1dc;
  undefined4 local_1d0;
  undefined4 local_1cc;
  float local_1c0;
  float local_1bc;
  float local_1b0;
  float local_1ac;
  undefined4 local_1a0;
  undefined4 local_19c;
  float local_190;
  float local_18c;
  float local_180;
  float local_17c;
  float local_170;
  float local_16c;
  longlong *local_158;
  longlong local_150 [2];
  undefined8 local_140;
  undefined8 local_138;
  undefined8 local_130;
  undefined1 local_128 [8];
  longlong *local_120;
  undefined **local_118;
  longlong local_110;
  longlong *plStack_108;
  undefined ***local_e0;
  ulonglong local_d8;
  
  local_130 = 0xfffffffffffffffe;
  local_d8 = DAT_1403fff60 ^ (ulonglong)auStack_378;
  local_2c8 = param_1;
  uVar8 = FUN_1400b8f08(*(undefined8 *)(param_1 + 8));
  while( true ) {
    if ((uVar8 & 1) != 0) {
      return;
    }
    if (*(char *)(*(longlong *)(param_1 + 8) + 0x125e) != '\0') {
      return;
    }
    if ((((*(char *)(*(longlong *)(param_1 + 8) + 0x1267) != '\0') &&
         (cVar5 = FUN_14027c020(param_4), cVar5 == '\0')) && (param_4 != 0x1d5e)) &&
       (param_4 != 0x1d6a)) {
      return;
    }
    lVar9 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
    if (((((((*(short *)(lVar9 + 4) == 0xd88) && (param_4 != 0xc9e)) &&
           ((param_4 != 0x1b54 && ((param_4 != 0x1360 && (param_4 != 0x1458)))))) &&
          ((param_4 != 0x1f3a &&
           (((0x26 < param_4 - 0x15a8 ||
             ((0x4100444401U >> ((ulonglong)(param_4 - 0x15a8) & 0x3f) & 1) == 0)) &&
            (param_4 != 0x1be8)))))) &&
         (((param_4 != 0x1eee && (param_4 != 0x1bce)) &&
          ((param_4 != 0x1e4c && ((param_4 != 0x212e && (param_4 != 0x1e52)))))))) &&
        ((6 < param_4 - 0x2060 || ((0x55U >> (param_4 - 0x2060 & 0x1f) & 1) == 0)))) &&
       ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0)) {
      return;
    }
    if ((param_4 == 0) && ((*(uint *)(*(longlong *)(param_1 + 8) + 0x1224) >> 2 & 1) != 0)) {
      return;
    }
    if ((((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0) || (param_4 == 0)) ||
       (param_4 == 0xc02)) break;
    param_9 = '\0';
    param_4 = 0;
    uVar8 = FUN_1400b8f08();
  }
  FUN_1400ad08c();
  local_314 = '\0';
  lVar9 = *(longlong *)(param_1 + 8);
  if ((*(byte *)(lVar9 + 0x1226) & 1) == 0) {
    plVar15 = *(longlong **)(lVar9 + 0x1600);
    local_2f8 = 0;
    uVar8 = (ulonglong)((longlong)*(longlong **)(lVar9 + 0x1608) + (7 - (longlong)plVar15)) >> 3;
    if (*(longlong **)(lVar9 + 0x1608) < plVar15) {
      uVar8 = 0;
    }
    local_2d8 = uVar8;
    if (uVar8 != 0) {
      do {
        local_308 = (longlong *)*plVar15;
        if ((*(int *)((longlong)local_308 + 0x1c) == 0x1896) ||
           ((*(uint *)((longlong)local_308 + 0x1c) == param_4 && (param_4 != 0)))) {
          DAT_14040a8ac = DAT_14040a8ac + 0x1d;
          local_338 = CONCAT31(local_338._1_3_,param_9);
          local_340 = (float)CONCAT31(local_340._1_3_,param_8);
          local_348 = param_7;
          local_350 = (float *)CONCAT44(local_350._4_4_,param_6);
          local_358 = (undefined ***)CONCAT44(local_358._4_4_,param_5);
          (**(code **)(*local_308 + 0x88))(local_308,param_2,0);
          cVar5 = (**(code **)(*local_308 + 0x138))(local_308,3);
          uVar8 = local_2d8;
          if (cVar5 != '\0') {
            DAT_14040a8b0 = DAT_14040a8b0 + 232894.0;
            local_314 = '\x01';
          }
        }
        plVar15 = plVar15 + 1;
        local_2f8 = local_2f8 + 1;
        param_1 = local_2c8;
      } while (local_2f8 != uVar8);
    }
  }
  lVar9 = *(longlong *)(param_1 + 8);
  pfVar10 = (float *)FUN_1400b7fdc(lVar9,local_2e8);
  DAT_14040a8b0 = DAT_14040a8b0 + 7.0;
  param_2 = param_2 - *(float *)(lVar9 + 0x132c) * *pfVar10;
  param_3 = param_3 - *(float *)(lVar9 + 0x1330) * pfVar10[1];
  if (local_314 != '\0') {
    return;
  }
  local_2d0 = param_3;
  if (((param_4 == 0x1f2) || (param_4 - 0xe72 < 5)) &&
     ((*(uint *)(*(longlong *)(param_1 + 8) + 0x1224) >> 2 & 1) == 0)) {
    iVar6 = FUN_1402d3d58();
    if (iVar6 % 100 == 0x4c) {
      DAT_14040a8b0 = DAT_14040a8b0 + (float)(int)DAT_14040a8a8;
    }
    local_338 = local_338 & 0xffffff00;
    local_340 = (float)CONCAT31(local_340._1_3_,param_8);
    local_348 = param_7;
    local_350 = (float *)CONCAT44(local_350._4_4_,param_6);
    local_358 = (undefined ***)CONCAT44(local_358._4_4_,param_5);
    FUN_1400e6dc8(param_1,param_2,param_3);
  }
  local_2d8 = 0;
  local_310 = param_7;
  if (param_4 == 0) {
    uVar11 = FUN_1400a6ea0();
    local_2f8 = FUN_1402a5bcc(uVar11,0xfa,0);
    lVar9 = FUN_1400a20d8();
    local_308 = (longlong *)(*(longlong *)(lVar9 + 8) + 0xb4600);
  }
  else {
    uVar11 = FUN_1400a6ea0();
    local_2f8 = FUN_1402a5bcc(uVar11,param_4 & 0xffff,0);
    lVar9 = FUN_1400a20d8();
    local_308 = (longlong *)((longlong)(int)param_4 * 0x378 + *(longlong *)(lVar9 + 8));
  }
  if ((int)local_308[0xb] == 0x27) {
    DAT_14040a8ac = DAT_14040a8ac + 1;
    local_2b0 = 0x1fa40;
    local_2ac = 0x1fa40;
    local_2a4 = 0;
    uVar11 = FUN_1400a20d8();
    lVar9 = FUN_140278860(uVar11,param_4 + 1);
    local_2a8 = *(undefined4 *)(lVar9 + 0xc4);
    uVar12 = 0;
    uVar13 = uVar12;
    if (param_7 != 0xffffffff) {
      uVar13 = param_7;
    }
    local_314 = 0;
    if (param_8 != '\0') {
      local_314 = 0x20;
      DAT_14040a8b0 = DAT_14040a8b0 + 6.0 + 7.0;
      param_2 = param_2 + -8.0;
    }
    DAT_14040a8b0 = DAT_14040a8b0 + 6887.32;
    uVar7 = 0x3f000000;
    if (20.0 < ABS(*(float *)(*(longlong *)(param_1 + 8) + 0x1238))) {
      uVar7 = 0x3fc00000;
    }
    fVar20 = *(float *)(*(longlong *)(param_1 + 8) + 0x123c);
    if (-80.0 <= fVar20) {
      if (80.0 < fVar20) {
        DAT_14040a8b0 = DAT_14040a8b0 + 8.0;
        uVar12 = 3;
      }
    }
    else {
      DAT_14040a8b0 = DAT_14040a8b0 + 7.0;
      uVar12 = 1;
      DAT_14040a8ac = DAT_14040a8ac + 0x37;
    }
    cVar5 = FUN_1400d5f0c(*(undefined8 *)(param_1 + 8),1);
    if (cVar5 != '\0') {
      DAT_14040a8b0 = DAT_14040a8b0 + 1.0;
      uVar12 = 1;
      uVar7 = 0x3fc00000;
    }
    if ((uVar12 - 1 & 0xfffffffd) == 0) {
      param_3 = param_3 + 4.0;
    }
    fVar20 = *(float *)(*(longlong *)(param_1 + 8) + 0x132c);
    local_170 = param_2 + 4.0;
    local_16c = param_3 - 16.0;
    uVar11 = FUN_1401b4b9c();
    local_328 = 0;
    local_330 = (undefined4 *)CONCAT71(local_330._1_7_,1);
    local_348 = CONCAT31(local_348._1_3_,(char)uVar12);
    local_350 = (float *)&local_2b0;
    local_358 = (undefined ***)CONCAT44(local_358._4_4_,0x15180);
    local_340 = fVar20 * 0.5;
    local_338 = uVar7;
    FUN_1402a97e4(uVar11,&local_170,uVar13,local_314);
    return;
  }
  local_318 = 0;
  if (((int)local_308[0xb] == 4) || ((int)local_308[0xb] == 7)) {
    lVar9 = FUN_1400a2050();
    local_318 = *(uint *)(lVar9 + 0x2ec) / 200 & 1;
    if (param_9 != '\0') {
      local_318 = 1 - local_318;
    }
  }
  if (param_4 == 0x212e) {
    uVar13 = 0;
    if (20.0 < ABS(*(float *)(*(longlong *)(param_1 + 8) + 0x1238))) {
      lVar9 = FUN_1400a2050();
      uVar13 = *(uint *)(lVar9 + 0x2ec) / 200 & 1;
      if (param_9 != '\0') {
        uVar13 = 1 - uVar13;
      }
    }
    local_318 = uVar13;
    if (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\x04') {
      local_318 = 2;
    }
  }
  uVar13 = local_318;
  local_2f0 = *(float *)(param_1 + 0x48);
  local_2fc = *(float *)(param_1 + 0x4c);
  if (((int)local_308[0xb] == 0x19) && (0xe0 < (byte)param_7)) {
    DAT_14040a8b0 = DAT_14040a8b0 + 187876.0;
    uVar7 = FUN_1400d9bdc((int)(float)*(int *)((longlong)local_308 + 0x10c));
    local_310 = FUN_1400905d4(uVar7,param_7,0x3f800000);
  }
  local_314 = (param_4 - 0x1c80 & 0xfffffffd) == 0;
  if (((param_4 == 0x1cd8) && ((*(uint *)(*(longlong *)(param_1 + 8) + 0x1228) >> 0x13 & 1) == 0))
     && (*(float *)(*(longlong *)(param_1 + 8) + 0x1238) != 0.0)) {
    bVar4 = true;
  }
  else {
    bVar4 = false;
  }
  if ((((bool)local_314) || (bVar4)) || (param_4 == 0x1eee)) {
    if ((local_308[0x1f] == 0) || (*(char *)(*(longlong *)(param_1 + 8) + 0x16a8) != '\0')) {
      if ((!(bool)local_314) && ((!bVar4 && (param_4 != 0x1eee)))) goto LAB_1400e7731;
    }
    else {
      local_118 = std::
                  _Func_impl<<lambda_b1f85131264e6777ba746d9bc5b036f2>,std::allocator<int>,bool>::
                  vftable;
      local_e0 = &local_118;
      local_2c0 = param_1;
      plStack_2b8 = local_308;
      local_110 = param_1;
      plStack_108 = local_308;
      uVar11 = FUN_140298680();
      local_358 = &local_118;
      uVar11 = FUN_140298b1c(uVar11,local_128,1000,1);
      FUN_1400f0958(*(longlong *)(param_1 + 8) + 0x1698,uVar11);
      local_2e0 = local_120;
      if (local_120 != (longlong *)0x0) {
        LOCK();
        plVar15 = local_120 + 1;
        lVar9 = *plVar15;
        *(int *)plVar15 = (int)*plVar15 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*local_120)();
          LOCK();
          piVar1 = (int *)((longlong)local_2e0 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*local_2e0 + 8))();
          }
        }
      }
      *(undefined1 *)(*(longlong *)(param_1 + 8) + 0x16a8) = 1;
      local_2e0 = local_150;
      local_138 = 0xf;
      local_140 = 0;
      local_150[0]._0_1_ = 0;
      FUN_140004d38(local_150,local_308 + 0x1d,0);
      local_2a0 = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x1230);
      local_29c = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x1234);
      uVar11 = FUN_1400a6e70();
      FUN_1401a8bf8(uVar11,&local_2a0,local_150);
      uVar13 = local_318;
      if (local_e0 != (undefined ***)0x0) {
        (*(code *)(*local_e0)[4])
                  (local_e0,CONCAT71((int7)((ulonglong)&local_118 >> 8),local_e0 != &local_118));
        uVar13 = local_318;
      }
    }
  }
  else {
LAB_1400e7731:
    if (*(char *)(*(longlong *)(param_1 + 8) + 0x16a8) != '\0') {
      iVar6 = FUN_1402d3d58();
      if (iVar6 % 100 == 8) {
        DAT_14040a8b0 = DAT_14040a8b0 + (float)(int)DAT_14040a8a8;
      }
      lVar9 = *(longlong *)(param_1 + 8);
      if (*(longlong *)(lVar9 + 0x1698) != 0) {
        local_2e0 = &local_2c0;
        local_2c0 = 0;
        plStack_2b8 = (longlong *)0x0;
        uVar11 = *(undefined8 *)(lVar9 + 0x1698);
        if (*(longlong *)(lVar9 + 0x16a0) != 0) {
          LOCK();
          piVar1 = (int *)(*(longlong *)(lVar9 + 0x16a0) + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        FUN_140239a60(&local_2c0,uVar11);
        uVar11 = FUN_140298680();
        FUN_1400d45b0(uVar11,&local_2c0);
        local_2e0 = plStack_2b8;
        if (plStack_2b8 != (longlong *)0x0) {
          LOCK();
          plVar15 = plStack_2b8 + 1;
          lVar9 = *plVar15;
          *(int *)plVar15 = (int)*plVar15 + -1;
          UNLOCK();
          if ((int)lVar9 == 1) {
            (**(code **)*plStack_2b8)();
            LOCK();
            piVar1 = (int *)((longlong)local_2e0 + 0xc);
            iVar6 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar6 == 1) {
              (**(code **)(*local_2e0 + 8))();
            }
          }
        }
      }
      lVar9 = *(longlong *)(param_1 + 8);
      plVar15 = *(longlong **)(lVar9 + 0x16a0);
      *(undefined8 *)(lVar9 + 0x16a0) = 0;
      *(undefined8 *)(lVar9 + 0x1698) = 0;
      local_158 = plVar15;
      if (plVar15 != (longlong *)0x0) {
        LOCK();
        plVar2 = plVar15 + 1;
        lVar9 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*plVar15)(plVar15);
          LOCK();
          piVar1 = (int *)((longlong)plVar15 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*local_158 + 8))();
          }
        }
      }
      *(undefined1 *)(*(longlong *)(param_1 + 8) + 0x16a8) = 0;
      uVar13 = local_318;
    }
  }
  if ((*(int *)(*(longlong *)(param_1 + 8) + 0x15e4) != 0) && (0xe0 < (byte)local_310)) {
    local_310 = *(uint *)(*(longlong *)(param_1 + 8) + 0x15ec);
    DAT_14040a8ac = (DAT_14040a8ac + 0x1f) - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
  }
  if (param_4 == 0) {
    local_310 = param_6;
  }
  fVar20 = 8.0;
  iVar6 = DAT_14040a8ac;
  if (((((param_4 == 0x1048) || (param_4 == 0x139e)) || (param_4 == 0x145c)) ||
      ((param_4 == 0x1214 || (param_4 == 0x1354)))) && (0xe0 < (byte)local_310)) {
    fVar16 = 1.65073e-42;
    if (param_4 == 0x1214) {
      fVar16 = 6.18253e-42;
    }
    if (param_4 == 0x1354) {
      fVar16 = 7.02331e-42;
    }
    if (param_4 == 0x139e) {
      fVar16 = 7.03172e-42;
    }
    if (param_4 == 0x145c) {
      fVar16 = 7.30076e-42;
    }
    local_2e8[0] = fVar16;
    uVar11 = FUN_1400a6ea0();
    FUN_1402a5bcc(uVar11,fVar16,0);
    iVar14 = 0;
    if (*(int *)(*(longlong *)(param_1 + 8) + 0x15e4) == 0) {
      local_310 = 0x808080ff;
      iVar6 = DAT_14040a8ac;
    }
    else {
      DAT_14040a8ac = DAT_14040a8ac + 0x62;
      local_310 = ((int)(longlong)(((float)(local_310 >> 8 & 0xff) / 255.0) * 128.0) +
                  ((int)(longlong)(((float)(local_310 >> 0x18) / 255.0) * 128.0) * 0x100 +
                  (int)(longlong)(((float)(local_310 >> 0x10 & 0xff) / 255.0) * 128.0)) * 0x100) *
                  0x100 + 0xff;
      iVar6 = DAT_14040a8ac;
    }
    do {
      if (((param_4 == 0x139e) || (param_4 == 0x145c)) && (iVar14 == 0)) {
        if (*(int *)(*(longlong *)(param_1 + 8) + 0x15e4) == 0) {
          DAT_14040a8ac = iVar6 + 1;
          local_310 = 0xffffffff;
          iVar6 = DAT_14040a8ac;
          if (DAT_14040a8b0 < 177.948) {
            DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
            iVar6 = DAT_14040a8ac;
          }
        }
        else {
          local_310 = *(uint *)(*(longlong *)(param_1 + 8) + 0x15ec);
          DAT_14040a8b0 = DAT_14040a8b0 + 3.0;
        }
      }
      else {
        if (param_8 == '\0') {
          fVar16 = (float)(iVar14 << 3) + 16.0 + 8.0 + param_2;
        }
        else {
          fVar16 = param_2 - ((float)(iVar14 << 3) + 16.0 + 8.0);
        }
        if (param_4 == 0x1214) {
          if (param_8 == '\0') {
            fVar16 = fVar16 + 4.0;
          }
          else {
            DAT_14040a8ac = iVar6 + 0x1b;
            fVar16 = fVar16 + -4.0;
          }
          uVar11 = FUN_1400a2050();
          uVar7 = FUN_1400077e8(uVar11);
          iVar6 = FUN_140008a88(uVar7);
          fVar19 = (float)FUN_140091658(0x5dc,iVar14 * 0x2ee + iVar6);
          fVar16 = fVar16 + fVar19 * 2.0;
          uVar11 = FUN_1400a2050();
          uVar7 = FUN_1400077e8(uVar11);
          iVar6 = FUN_140008a88(uVar7);
          fVar19 = (float)FUN_140091658(1000,iVar14 * 500 + iVar6);
          fVar19 = (param_3 - 4.0) + fVar19 * 2.0;
        }
        else {
          fVar19 = param_3;
          if ((param_4 == 0x139e) || (param_4 == 0x145c)) {
            if (param_8 == '\0') {
              fVar16 = fVar16 + -12.0;
              DAT_14040a8ac = iVar6 + 1;
            }
            else {
              fVar16 = fVar16 + 12.0;
            }
          }
        }
        fVar19 = fVar19 + (*(float *)(*(longlong *)(param_1 + 8) + 0x123c) / 50.0 - 0.5);
        local_300 = iVar14 == 1;
        local_340._0_1_ = param_8;
        local_348 = local_310;
        local_350._0_4_ = param_6;
        local_358 = (undefined ***)((ulonglong)local_358 & 0xffffffff00000000);
        local_338._0_1_ = local_300;
        FUN_1400e6dc8(param_1,fVar16,fVar19,local_2e8[0]);
        if (DAT_14040a8b0 < 27.801) {
          DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
        }
        local_338 = CONCAT31(local_338._1_3_,local_300);
        local_340 = (float)CONCAT31(local_340._1_3_,param_8);
        local_348 = local_310;
        local_350 = (float *)CONCAT44(local_350._4_4_,param_6);
        local_358 = (undefined ***)((ulonglong)local_358 & 0xffffffff00000000);
        FUN_1400e9190(param_1,fVar16,fVar19);
        iVar6 = DAT_14040a8ac;
        if (*(int *)(*(longlong *)(param_1 + 8) + 0x15e4) == 0) {
          local_310 = 0xffffffff;
        }
        else {
          local_310 = *(uint *)(*(longlong *)(param_1 + 8) + 0x15ec);
        }
      }
      iVar14 = iVar14 + 1;
      uVar13 = local_318;
    } while (iVar14 < 2);
  }
  local_318 = *(byte *)(local_308 + 0xc) + uVar13;
  DAT_14040a8ac = iVar6 + 0x34;
  if ((param_4 == 0x962) &&
     ((*(int *)(*(longlong *)(param_1 + 8) + 0x1358) == 8 ||
      (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\f')))) {
    local_318 = local_318 + 2;
  }
  uVar13 = local_318;
  local_2e0 = (longlong *)CONCAT44(local_2e0._4_4_,local_318);
  if (param_9 != '\0') {
    lVar9 = *(longlong *)(param_1 + 8);
    uVar7 = *(undefined4 *)(lVar9 + 0x12b4);
    *(undefined4 *)(lVar9 + 0x12b4) = *(undefined4 *)(lVar9 + 0x12bc);
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x12bc) = uVar7;
  }
  local_2e8[0] = 1.0;
  local_2ec = local_318;
  cVar5 = FUN_14027bdac(param_4);
  if (cVar5 == '\0') {
    if ((param_4 == 0x2f8) ||
       ((cVar5 = FUN_14027bd20(param_4), cVar5 != '\0' && (param_4 != 0x8a8)))) {
      if (DAT_14040a8b0 < 16.766) {
        DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
      }
      param_5 = *(float *)(*(longlong *)(param_1 + 8) + 0x12b4);
      if ((((param_5 < -0.5) && (param_4 != 0x62e)) && (param_4 != 0x950)) &&
         ((param_4 != 0x95a && (param_4 != 0x126a)))) {
        uVar13 = uVar13 + 1;
        local_318 = uVar13;
      }
      if (((param_4 == 0x2fe) || (param_4 == 0x4fa)) ||
         ((param_4 == 0x62e || (((param_4 == 0x950 || (param_4 == 0x95a)) || (param_4 == 0x10a6)))))
         ) {
        param_5 = param_5 + 1.0;
      }
    }
    else {
      cVar5 = FUN_14027bfd0(param_4);
      if (((cVar5 == '\0') && (param_4 != 0x8a8)) &&
         ((param_4 != 0xc02 && (cVar5 = FUN_14027c020(param_4), cVar5 == '\0')))) {
        cVar5 = FUN_14027c788(param_4);
        if (cVar5 == '\0') {
          if (param_4 == 0x1be8) {
            param_5 = *(float *)(*(longlong *)(param_1 + 8) + 0x12b4);
          }
          else {
            cVar5 = FUN_14027c760(param_4);
            if ((cVar5 == '\0') && (cVar5 = FUN_14027bed4(param_4), cVar5 == '\0')) {
              if (param_4 == 0x20b2) {
                param_5 = -1.0;
                DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
              }
              else if (param_4 == 0x2140) {
                param_5 = -1.0;
                DAT_14040a8b0 = DAT_14040a8b0 + 5791.38;
              }
              else {
                param_5 = 0.0;
              }
            }
            else {
              param_5 = *(float *)(*(longlong *)(param_1 + 8) + 0x12b4) - 3.0;
            }
          }
        }
        else {
          param_5 = *(float *)(*(longlong *)(param_1 + 8) + 0x12b4);
          if (param_5 < -0.5) {
            uVar13 = uVar13 + 1;
            DAT_14040a8ac = DAT_14040a8ac + 0x4f;
            local_318 = uVar13;
          }
        }
      }
      else {
        param_5 = *(float *)(*(longlong *)(param_1 + 8) + 0x12b4) - 2.0;
        if ((param_4 == 0x6cc) || (cVar5 = FUN_14027c020(param_4), cVar5 != '\0')) {
          param_5 = param_5 + -1.0;
        }
        else if (param_4 == 0xc9e) {
          param_5 = param_5 + 2.0;
          DAT_14040a8ac = DAT_14040a8ac + 0x13;
        }
        else if (param_4 == 0x8a8) {
          fVar16 = (float)FUN_14009045c(300);
          if (fVar16 <= 0.0) {
            if (DAT_14040a8b0 < 177.274) {
              DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
            }
          }
          else {
            uVar13 = uVar13 + 1;
            local_318 = uVar13;
          }
          param_5 = param_5 + -10.0;
          DAT_14040a8b0 = DAT_14040a8b0 + 0.0;
        }
        else if (param_4 == 0xa0e) {
          param_5 = param_5 + -6.0;
        }
        else if (param_4 == 0x137e) {
          DAT_14040a8ac = DAT_14040a8ac + 0x24;
          if ((*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\x02') &&
             (uVar13 = uVar13 + 1, local_318 = uVar13, DAT_14040a8b0 < 196.787)) {
            DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
          }
          param_5 = param_5 + -2.0;
        }
        else if (param_4 == 0x1eee) {
          param_5 = param_5 + 2.0;
        }
      }
    }
  }
  else {
    local_2e8[0] = 2.0;
    DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
    param_5 = param_5 + -0.5;
    if ((*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\x04') &&
       ((param_4 - 0x1dd8 & 0xfffffffd) == 0)) {
      uVar11 = FUN_1400a2050();
      uVar7 = FUN_1400077e8(uVar11);
      uVar12 = FUN_140008a88(uVar7);
      if (((ulonglong)uVar12 / 200 & 1) == 0) goto LAB_1400e7e15;
      uVar13 = uVar13 + 2;
      DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
      local_318 = uVar13;
    }
    else {
LAB_1400e7e15:
      if ((param_4 != 0x3f4) &&
         (pfVar10 = (float *)(*(longlong *)(param_1 + 8) + 0x12b4),
         *pfVar10 <= -0.5 && *pfVar10 != -0.5)) {
        uVar13 = uVar13 + 1;
        local_318 = uVar13;
      }
    }
    if (param_4 == 0x1386) {
      param_5 = param_5 + -5.0;
    }
    if (((param_4 == 0x1796) || (param_4 == 0x1798)) || (param_4 == 0x1f76)) {
      param_5 = param_5 + -4.0;
    }
    if (((((param_4 == 0x1832) || (param_4 == 0x1834)) ||
         ((param_4 == 0x1d8a || ((param_4 == 0x1dd8 || (param_4 == 0x1dda)))))) ||
        (param_4 == 0x1ee2)) ||
       (((param_4 - 0x207a < 0x37 &&
         ((0x40040000000001U >> ((ulonglong)(param_4 - 0x207a) & 0x3f) & 1) != 0)) ||
        (param_4 == 0x21a0)))) {
      param_5 = param_5 + -5.0;
    }
  }
  fVar16 = local_2f0;
  fVar19 = ((local_2f0 * *(float *)(*(longlong *)(param_1 + 8) + 0x12b4)) / local_2e8[0] + local_2d0
           ) - local_2fc * param_5;
  if ((((param_4 == 0x1360) || (param_4 == 0x1458)) ||
      (((param_4 == 0x1f3a ||
        ((param_4 - 0x15a8 < 0x27 &&
         ((0x4100044001U >> ((ulonglong)(param_4 - 0x15a8) & 0x3f) & 1) != 0)))) ||
       (param_4 == 0x1be8)))) || ((param_4 == 0x1bce || (fVar18 = param_2, local_314 != '\0')))) {
    DAT_14040a8b0 = DAT_14040a8b0 + 126700.0;
    if (*(char *)(*(longlong *)(param_1 + 8) + 0x1265) == '\0') {
      fVar18 = 16.0;
    }
    else {
      fVar18 = -16.0;
    }
    DAT_14040a8ac = DAT_14040a8ac + 1;
    fVar19 = local_2fc * 4.0 + fVar19;
    fVar18 = fVar18 * local_2f0 + param_2;
  }
  if (param_4 == 0x1cd8) {
    if (*(char *)(*(longlong *)(param_1 + 8) + 0x1265) == '\0') {
      fVar20 = 16.0;
    }
    else {
      fVar20 = -16.0;
    }
    fVar18 = fVar18 + fVar20 * local_2f0;
    fVar20 = local_2fc * 6.0;
  }
  else {
    if ((param_4 == 0x1e4c) || (param_4 == 0x212e)) {
      if (*(char *)(*(longlong *)(param_1 + 8) + 0x1265) == '\0') {
        fVar17 = 16.0;
      }
      else {
        fVar17 = -16.0;
      }
      fVar18 = fVar18 + fVar17 * local_2f0;
      fVar19 = fVar19 - local_2fc * 2.0;
      DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
    }
    if (((param_4 - 0x2060 & 0xfffffff9) == 0) &&
       ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0)) {
      if (*(char *)(*(longlong *)(param_1 + 8) + 0x1265) == '\0') {
        fVar17 = -4.0;
      }
      else {
        fVar17 = 4.0;
      }
      fVar18 = fVar18 + fVar17 * local_2f0;
      fVar19 = fVar19 + local_2fc * 5.0;
      DAT_14040a8ac = DAT_14040a8ac + 0x44;
    }
    if ((((((((param_4 == 0x1832) || (param_4 == 0x1834)) || (param_4 == 0x1b54)) ||
           ((param_4 == 0x1bea || (param_4 == 0x1f28)))) ||
          ((param_4 - 0x1d5e < 0x2d &&
           ((0x100000001001U >> ((longlong)(int)(param_4 - 0x1d5e) & 0x3fU) & 1) != 0)))) ||
         (((param_4 == 0x1dd8 || (param_4 == 0x1dda)) || (param_4 == 0x1eee)))) ||
        (((param_4 == 0x1ee2 || (param_4 == 0x1f76)) ||
         ((param_4 - 0x207a < 0x37 &&
          ((0x40040000000001U >> ((ulonglong)(param_4 - 0x207a) & 0x3f) & 1) != 0)))))) ||
       (param_4 == 0x21a0)) {
      if (*(char *)(*(longlong *)(param_1 + 8) + 0x1265) == '\0') {
        fVar17 = 16.0;
      }
      else {
        fVar17 = -16.0;
      }
      fVar18 = fVar18 + local_2f0 * fVar17;
    }
    if (param_4 == 0x17b0) {
      if (*(char *)(*(longlong *)(param_1 + 8) + 0x1265) != '\0') {
        fVar20 = -8.0;
      }
      fVar18 = fVar18 + local_2f0 * fVar20;
      fVar19 = fVar19 + local_2fc * 6.0;
      goto LAB_1400e84e9;
    }
    if (param_4 != 0x1b46) goto LAB_1400e84e9;
    if (*(char *)(*(longlong *)(param_1 + 8) + 0x1265) == '\0') {
      fVar20 = 32.0;
    }
    else {
      fVar20 = -32.0;
    }
    fVar18 = fVar18 + local_2f0 * fVar20;
    if ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0) {
      fVar20 = 4.0;
    }
    else {
      fVar20 = 0.0;
    }
    fVar20 = fVar20 * *(float *)(param_1 + 0x4c);
  }
  fVar19 = fVar19 + fVar20;
LAB_1400e84e9:
  if (((*(uint *)(local_308 + 0xb) < 0x28) &&
      ((0xc008500000U >> ((longlong)(int)local_308[0xb] & 0x3fU) & 1) != 0)) &&
     (0xe0 < (byte)param_7)) {
    lVar9 = FUN_1400a20d8();
    local_2d8 = (longlong)(int)(param_4 + 1) * 0x378 + *(longlong *)(lVar9 + 8);
    DAT_14040a8ac = DAT_14040a8ac + 1;
    local_310 = FUN_1400905d4(*(undefined4 *)(local_2d8 + 0xc4),param_7,0x3f800000);
  }
  uVar8 = 0;
  if (((local_2f8 == 0) ||
      ((*(int *)(local_2f8 + 0x20) == 2000000000 && (*(longlong *)(local_2f8 + 0x60) == 0)))) ||
     ((*(int *)(local_2f8 + 0x30) == 0 || (*(int *)(local_2f8 + 0x2c) == 0)))) {
    FUN_1400999a8("Error with shoes!");
  }
  else {
    if (((param_4 == 0x1bea) || (param_4 == 0x1f28)) &&
       (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\x04')) {
      lVar9 = FUN_1400a2050();
      uVar8 = (ulonglong)*(uint *)(lVar9 + 0x2ec) %
              (ulonglong)*(uint *)((longlong)local_308 + 0x10c);
      local_318 = uVar13 + (*(uint *)(lVar9 + 0x2ec) / *(uint *)((longlong)local_308 + 0x10c) & 1) *
                           2;
    }
    cVar5 = FUN_14027c020(param_4,uVar8);
    if (((cVar5 == '\0') || (*(char *)(*(longlong *)(param_1 + 8) + 0x1267) == '\0')) ||
       (param_4 == 0x1b54)) {
      local_260 = 0;
      local_25c = 0;
      local_250 = fVar16;
      local_24c = local_2fc;
      bVar3 = *(byte *)((longlong)local_308 + 0x61);
      local_240 = fVar18;
      local_23c = fVar19;
      uVar11 = FUN_1401b4b80();
      local_320 = 0;
      local_328 = param_8;
      local_330 = &local_260;
      local_338 = 0;
      local_340 = (float)local_310;
      local_348 = 2;
      local_350 = &local_250;
      local_358 = (undefined ***)&local_240;
      FUN_1402a70d8(uVar11,local_2f8,local_318,(uint)bVar3 * 2 + 1);
      DAT_14040a8ac = DAT_14040a8ac + 0x12;
      uVar13 = local_310;
    }
    else {
      local_290 = 0;
      local_28c = 0;
      local_280 = fVar16;
      local_27c = local_2fc;
      local_270 = fVar18;
      local_26c = fVar19;
      uVar11 = FUN_1401b4b80();
      uVar13 = local_310;
      local_320 = 0;
      local_328 = param_8;
      local_330 = &local_290;
      local_338 = 0;
      local_340 = (float)local_310;
      local_348 = 2;
      local_350 = &local_280;
      local_358 = (undefined ***)&local_270;
      FUN_1402a70d8(uVar11,local_2f8,2,5);
    }
    if (((*(uint *)(local_308 + 0xb) < 0x28) &&
        ((0xc008500000U >> ((longlong)(int)local_308[0xb] & 0x3fU) & 1) != 0)) &&
       (0xe0 < (byte)uVar13)) {
      DAT_14040a8ac = DAT_14040a8ac + 1;
      local_310 = FUN_1400905d4(*(undefined4 *)(local_2d8 + 200),param_7,0x3f800000);
      uVar13 = local_318;
      if ((int)local_308[0xb] == 0x1b) {
        local_310 = param_6;
      }
      local_230 = 0;
      local_22c = 0;
      local_220 = fVar16;
      local_21c = local_2fc;
      bVar3 = *(byte *)((longlong)local_308 + 0x61);
      local_210 = fVar18;
      local_20c = fVar19;
      uVar11 = FUN_1401b4b80();
      local_320 = 0;
      local_328 = param_8;
      local_330 = &local_230;
      local_338 = 0;
      local_340 = (float)local_310;
      local_348 = 2;
      local_350 = &local_220;
      local_358 = (undefined ***)&local_210;
      FUN_1402a70d8(uVar11,local_2f8,uVar13 + 1,(uint)bVar3 * 2 + 1);
      param_1 = local_2c8;
    }
    if (((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0) || (param_4 == 0xc02)) {
      cVar5 = FUN_14027bdac(param_4);
      iVar6 = DAT_14040a8ac;
      if (cVar5 == '\0') {
        if ((param_4 == 0x2f8) ||
           ((cVar5 = FUN_14027bd20(param_4), cVar5 != '\0' && (param_4 != 0x8a8)))) {
          if ((param_4 == 0x2fe) ||
             ((((param_4 == 0x4fa || (param_4 == 0x62e)) || (param_4 == 0x950)) ||
              ((param_4 == 0x95a || (param_4 == 0x10a6)))))) {
            param_5 = *(float *)(*(longlong *)(param_1 + 8) + 0x12bc) + 1.0;
            DAT_14040a8b0 = DAT_14040a8b0 + 107742.0;
          }
          else {
            DAT_14040a8b0 = DAT_14040a8b0 + 167016.0;
            param_5 = *(float *)(*(longlong *)(param_1 + 8) + 0x12bc);
          }
          pfVar10 = (float *)(*(longlong *)(param_1 + 8) + 0x12b4);
          uVar13 = local_318;
          if (((*pfVar10 <= -0.5 && *pfVar10 != -0.5) && (param_4 != 0x62e)) &&
             ((param_4 != 0x950 && ((param_4 != 0x95a && (param_4 != 0x126a)))))) {
            uVar13 = local_2ec + 1;
          }
        }
        else {
          cVar5 = FUN_14027bfd0(param_4);
          if ((((cVar5 == '\0') && (param_4 != 0x8a8)) && (param_4 != 0xc02)) &&
             (cVar5 = FUN_14027c020(param_4), cVar5 == '\0')) {
            cVar5 = FUN_14027c788(param_4);
            if ((cVar5 == '\0') && (param_4 != 0x1be8)) {
              cVar5 = FUN_14027c760(param_4);
              if ((cVar5 != '\0') ||
                 (cVar5 = FUN_14027bed4(param_4), uVar13 = local_318, cVar5 != '\0')) {
                DAT_14040a8b0 = DAT_14040a8b0 + 7.0;
                param_5 = *(float *)(*(longlong *)(param_1 + 8) + 0x12bc) - 3.0;
                uVar13 = local_318;
              }
            }
            else {
              param_5 = *(float *)(*(longlong *)(param_1 + 8) + 0x12bc);
              uVar13 = local_318;
            }
          }
          else {
            param_5 = *(float *)(*(longlong *)(param_1 + 8) + 0x12bc) - 2.0;
            DAT_14040a8b0 = DAT_14040a8b0 + 219021.0;
            if ((param_4 == 0x6cc) || (cVar5 = FUN_14027c020(param_4), cVar5 != '\0')) {
              param_5 = param_5 + -1.0;
              uVar13 = local_318;
            }
            else {
              uVar13 = local_318;
              if (param_4 == 0xc9e) {
                DAT_14040a8b0 = DAT_14040a8b0 + 71941.0;
                param_5 = param_5 + 2.0;
              }
              else if (param_4 == 0x8a8) {
                fVar20 = (float)FUN_14009045c(300);
                if (fVar20 <= 0.0) {
                  uVar13 = local_2ec;
                  if (DAT_14040a8b0 < 136.985) {
                    DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
                  }
                }
                else {
                  uVar13 = local_2ec + 1;
                }
                param_5 = param_5 + -10.0;
              }
              else if (param_4 == 0xa0e) {
                param_5 = param_5 + -6.0;
                if (DAT_14040a8b0 < 95.9785) {
                  DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
                }
              }
              else if (param_4 == 0x137e) {
                param_5 = param_5 + -2.0;
                uVar13 = (int)local_2e0 + 1;
                if (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) != '\x02') {
                  uVar13 = local_318;
                }
              }
              else if (param_4 == 0x1eee) {
                DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
                param_5 = param_5 + 2.0;
              }
            }
          }
        }
      }
      else {
        local_2e8[0] = 2.0;
        DAT_14040a8ac = DAT_14040a8ac + 1;
        uVar13 = local_318;
        if ((param_4 != 0x3f4) &&
           (pfVar10 = (float *)(*(longlong *)(param_1 + 8) + 0x12b4),
           *pfVar10 <= -0.5 && *pfVar10 != -0.5)) {
          DAT_14040a8ac = iVar6 + 0x5e;
          uVar13 = local_2ec + 1;
        }
      }
    }
    else {
      if (param_8 == '\0') {
        DAT_14040a8ac = DAT_14040a8ac + 1;
        param_2 = param_2 - fVar16 * 10.0;
        if (DAT_14040a8b0 < 29.5743) {
          DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
        }
      }
      else {
        param_2 = param_2 + fVar16 * 10.0;
        DAT_14040a8ac = DAT_14040a8ac + 0x46;
      }
      param_8 = param_8 == '\0';
      uVar13 = local_318;
    }
    local_318 = uVar13;
    fVar19 = local_2fc;
    uVar13 = local_318;
    lVar9 = *(longlong *)(param_1 + 8);
    fVar20 = ((fVar16 * *(float *)(lVar9 + 0x12bc)) / local_2e8[0] + local_2d0) -
             local_2fc * param_5;
    if ((((param_4 == 0x1360) || (param_4 == 0x1458)) || (param_4 == 0x1f3a)) ||
       (((param_4 - 0x15a8 < 0x27 &&
         ((0x4100044001U >> ((ulonglong)(param_4 - 0x15a8) & 0x3f) & 1) != 0)) ||
        ((param_4 == 0x1bce || ((param_4 == 0x1be8 || (local_314 != '\0')))))))) {
      if (*(char *)(lVar9 + 0x1265) == '\0') {
        fVar18 = -16.0;
      }
      else {
        fVar18 = 16.0;
      }
      param_2 = fVar18 * fVar16 + param_2;
      fVar20 = local_2fc * 4.0 + fVar20;
    }
    fVar18 = 4.0;
    if (param_4 == 0x1cd8) {
      if (*(char *)(lVar9 + 0x1265) == '\0') {
        fVar17 = -16.0;
      }
      else {
        fVar17 = 16.0;
      }
      param_2 = param_2 + fVar17 * fVar16;
      fVar20 = fVar20 + local_2fc * 6.0;
      DAT_14040a8ac = DAT_14040a8ac + 2;
    }
    else {
      if ((param_4 == 0x1e4c) || (param_4 == 0x212e)) {
        if (*(char *)(lVar9 + 0x1265) == '\0') {
          fVar17 = -16.0;
        }
        else {
          fVar17 = 16.0;
        }
        param_2 = param_2 + fVar17 * fVar16;
        fVar20 = fVar20 - local_2fc * 2.0;
      }
      if (((param_4 - 0x2060 & 0xfffffff9) == 0) && ((*(byte *)(lVar9 + 0x1226) & 1) == 0)) {
        if (*(char *)(lVar9 + 0x1265) == '\0') {
          fVar17 = -4.0;
        }
        else {
          fVar17 = 4.0;
        }
        param_2 = param_2 + fVar17 * fVar16;
        fVar20 = fVar20 + local_2fc * 5.0;
      }
      if (((((((param_4 == 0x1832) || (param_4 == 0x1834)) || (param_4 == 0x1b54)) ||
            ((param_4 == 0x1bea || (param_4 == 0x1f28)))) ||
           ((param_4 - 0x1d5e < 0x2d &&
            ((0x100000001001U >> ((ulonglong)(param_4 - 0x1d5e) & 0x3f) & 1) != 0)))) ||
          ((((param_4 == 0x1dd8 || (param_4 == 0x1dda)) || (param_4 == 0x1eee)) ||
           ((param_4 == 0x1ee2 || (param_4 == 0x1f76)))))) ||
         (((param_4 - 0x207a < 0x37 &&
           ((0x40040000000001U >> ((ulonglong)(param_4 - 0x207a) & 0x3f) & 1) != 0)) ||
          (param_4 == 0x21a0)))) {
        if (*(char *)(lVar9 + 0x1265) == '\0') {
          fVar17 = -16.0;
        }
        else {
          fVar17 = 16.0;
        }
        param_2 = param_2 + fVar17 * fVar16;
      }
    }
    if (((*(uint *)(local_308 + 0xb) < 0x28) &&
        ((0xc008500000U >> ((longlong)(int)local_308[0xb] & 0x3fU) & 1) != 0)) &&
       (0xe0 < (byte)param_7)) {
      local_310 = FUN_1400905d4(*(undefined4 *)(local_2d8 + 0xc4),param_7,0x3f800000);
    }
    if (param_4 == 0x1b46) {
      if ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) != 0) {
        fVar18 = 0.0;
      }
      fVar20 = fVar20 + fVar18 * *(float *)(param_1 + 0x4c);
      DAT_14040a8b0 = DAT_14040a8b0 + 221991.0;
    }
    cVar5 = FUN_14027c020(param_4);
    if (((cVar5 == '\0') || (*(char *)(*(longlong *)(param_1 + 8) + 0x1267) == '\0')) ||
       (param_4 == 0x1b54)) {
      local_1d0 = 0;
      local_1cc = 0;
      local_1c0 = fVar16;
      local_1bc = fVar19;
      iVar6 = (uint)*(byte *)((longlong)local_308 + 0x61) * 2;
      local_1b0 = param_2;
      local_1ac = fVar20;
      uVar11 = FUN_1401b4b80();
      local_330 = &local_1d0;
      local_350 = &local_1c0;
      local_358 = (undefined ***)&local_1b0;
      uVar13 = local_318;
      uVar12 = local_318;
    }
    else {
      local_200 = 0;
      local_1fc = 0;
      local_1f0 = fVar16;
      local_1ec = fVar19;
      local_1e0 = param_2;
      local_1dc = fVar20;
      uVar11 = FUN_1401b4b80();
      local_330 = &local_200;
      local_350 = &local_1f0;
      local_358 = (undefined ***)&local_1e0;
      iVar6 = 5;
      uVar12 = 3;
    }
    local_320 = 0;
    local_328 = param_8;
    local_338 = 0;
    local_348 = 2;
    local_340 = (float)local_310;
    FUN_1402a70d8(uVar11,local_2f8,uVar12,iVar6);
    if (((*(uint *)(local_308 + 0xb) < 0x28) &&
        ((0xc008500000U >> ((longlong)(int)local_308[0xb] & 0x3fU) & 1) != 0)) &&
       (0xe0 < (byte)param_7)) {
      uVar12 = FUN_1400905d4(*(undefined4 *)(local_2d8 + 200),param_7,0x3f800000);
      if ((int)local_308[0xb] == 0x1b) {
        uVar12 = param_6;
      }
      local_1a0 = 0;
      local_19c = 0;
      local_190 = fVar16;
      local_18c = fVar19;
      bVar3 = *(byte *)((longlong)local_308 + 0x61);
      local_180 = param_2;
      local_17c = fVar20;
      uVar11 = FUN_1401b4b80();
      local_320 = 0;
      local_328 = param_8;
      local_330 = &local_1a0;
      local_338 = 0;
      local_348 = 2;
      local_350 = &local_190;
      local_358 = (undefined ***)&local_180;
      local_340 = (float)uVar12;
      FUN_1402a70d8(uVar11,local_2f8,uVar13 + 1,(uint)bVar3 * 2);
      param_1 = local_2c8;
    }
    if (param_9 != '\0') {
      lVar9 = *(longlong *)(param_1 + 8);
      uVar7 = *(undefined4 *)(lVar9 + 0x12b4);
      *(undefined4 *)(lVar9 + 0x12b4) = *(undefined4 *)(lVar9 + 0x12bc);
      *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x12bc) = uVar7;
    }
  }
  return;
}


