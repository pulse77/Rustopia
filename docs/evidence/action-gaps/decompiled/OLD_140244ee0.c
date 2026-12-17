
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140244ee0(longlong param_1)

{
  bool bVar1;
  char cVar2;
  short sVar3;
  longlong lVar4;
  longlong lVar5;
  longlong lVar6;
  undefined8 uVar7;
  char *pcVar8;
  undefined1 *puVar9;
  undefined4 uVar10;
  float fVar11;
  undefined1 auStack_b8 [40];
  undefined1 local_90 [16];
  undefined8 local_80;
  undefined8 local_78;
  undefined8 local_70;
  undefined1 local_68;
  undefined7 uStack_67;
  undefined8 local_58;
  ulonglong local_50;
  ulonglong local_48;
  
  local_70 = 0xfffffffffffffffe;
  local_48 = DAT_1403fff60 ^ (ulonglong)auStack_b8;
  if ((*(char *)(param_1 + 0x220) == '\0') && ((*(byte *)(param_1 + 0x230) & 1) == 0)) {
    if (*(char *)(param_1 + 0x249) == '\0') {
      DAT_14040b7ac = DAT_14040b7ac + 1;
      if ((*(short *)(param_1 + 0x33e) == 0x6f4) && ((*(byte *)(param_1 + 0x232) & 1) == 0)) {
        uVar10 = 0x11;
        pcVar8 = "audio/lb_sfx1.wav";
        goto LAB_140244f6d;
      }
      if (*(short *)(param_1 + 0x342) == 0x1cb4) {
        uVar7 = FUN_1400a20d8();
        lVar4 = FUN_1402788a8(uVar7,0x1cb4);
        if (*(longlong *)(lVar4 + 0xf8) != 0) {
          DAT_14040b7ac = DAT_14040b7ac + 1;
          uVar7 = FUN_1400a20d8();
          lVar4 = FUN_1402788a8(uVar7,0x1cb4);
          local_50 = 0xf;
          local_58 = 0;
          local_68 = 0;
          FUN_140004d38(&local_68,lVar4 + 0xe8,0,0xffffffffffffffff);
          local_78 = 0xf;
          local_80 = 0;
          local_90[0] = 0;
          FUN_140004d38(local_90,&local_68,0,0xffffffffffffffff);
          FUN_1402448a4(param_1,local_90);
          if (0xf < local_50) {
            FUN_140004184(CONCAT71(uStack_67,local_68),local_50 + 1,1);
          }
          goto LAB_1402451f4;
        }
      }
      sVar3 = *(short *)(param_1 + 0x342);
      if (((((sVar3 == 0x139a) || (sVar3 == 0x139e)) || (sVar3 == 0x145a)) || (sVar3 == 0x145c)) &&
         ((*(byte *)(param_1 + 0x232) & 1) == 0)) {
        uVar7 = 0x12;
        pcVar8 = "audio/chicken2.wav";
      }
      else {
        if ((sVar3 != 0x18e4) && (*(short *)(param_1 + 0x346) != 0x1e10)) {
          if ((*(short *)(param_1 + 0x348) != 0x1e36) ||
             ((*(char *)(param_1 + 0x189) == '\0' &&
              (((*(float *)(param_1 + 0x250) - *(float *)(param_1 + 0x25c) * 0.5 < 0.0 ||
                (*(char *)(param_1 + 0x184) != '\0')) ||
               ((*(char *)(param_1 + 0x1e8) == '\0' &&
                ((((*(char *)(param_1 + 0x222) == '\0' && (*(char *)(param_1 + 0x221) == '\0')) ||
                  ((*(byte *)(param_1 + 0x230) & 1) == 0)) &&
                 ((*(char *)(param_1 + 0x284) == '\0' && (*(char *)(param_1 + 0x249) == '\0'))))))))
              )))) {
            local_78 = 0xf;
            local_80 = 0;
            local_90[0] = 0;
            FUN_140004e60(local_90,"audio/jump.wav",0xe);
            FUN_1402448a4(param_1,local_90);
            DAT_14040b7ac = DAT_14040b7ac + 1;
          }
          goto LAB_1402451f4;
        }
        DAT_14040b7b0 = DAT_14040b7b0 + 120172.0;
        uVar7 = 0x21;
        pcVar8 = "audio/startopia_jump_thruster.wav";
      }
      local_78 = 0xf;
      local_80 = 0;
      local_90[0] = 0;
      FUN_140004e60(local_90,pcVar8,uVar7);
      puVar9 = local_90;
    }
    else {
      uVar10 = 0xf;
      pcVar8 = "audio/bloop.wav";
LAB_140244f6d:
      local_68 = 0;
      local_58 = 0;
      local_50 = 0xf;
      FUN_140004e60(&local_68,pcVar8,uVar10);
      puVar9 = &local_68;
    }
    FUN_1402448a4(param_1,puVar9);
  }
LAB_1402451f4:
  lVar4 = param_1 + 0x3c8;
  FUN_1400b5394(lVar4);
  if (*(longlong *)(param_1 + 0x1c8) != 0) {
    FUN_1400b9274(lVar4);
    FUN_1400b92bc(lVar4);
    if (103.916 <= DAT_14040b7b0) {
      return;
    }
    DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
    return;
  }
  if (*(float *)(param_1 + 0x250) - *(float *)(param_1 + 0x25c) * 0.5 < 0.0) goto LAB_140245503;
  if (*(char *)(param_1 + 0x184) == '\0') {
    if ((*(char *)(param_1 + 0x1e8) == '\0') &&
       ((((*(char *)(param_1 + 0x222) == '\0' && (*(char *)(param_1 + 0x221) == '\0')) ||
         ((*(byte *)(param_1 + 0x230) & 1) == 0)) &&
        ((*(char *)(param_1 + 0x284) == '\0' && (*(char *)(param_1 + 0x249) == '\0'))))))
    goto LAB_140245503;
    *(undefined1 *)(param_1 + 0x284) = 0;
    if ((*(short *)(param_1 + 0x348) == 0x1d9e) ||
       (cVar2 = FUN_14027220c(*(short *)(param_1 + 0x348)), cVar2 != '\0')) {
      if (*(longlong *)(param_1 + 0x1c8) == 0) {
        *(uint *)(param_1 + 0x1dc) = *(uint *)(param_1 + 0x1dc) | 0x80000;
      }
      *(undefined1 *)(param_1 + 0x188) = 1;
      DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
    }
    if ((((*(short *)(param_1 + 0x346) == 0x1e10) ||
         (sVar3 = *(short *)(param_1 + 0x348), sVar3 == 0x1e9a)) || (sVar3 == 0x1e36)) ||
       (cVar2 = FUN_1402721ac(sVar3), cVar2 != '\0')) {
      if (*(longlong *)(param_1 + 0x1c8) == 0) {
        *(uint *)(param_1 + 0x1dc) = *(uint *)(param_1 + 0x1dc) | 0x4000000;
      }
      *(undefined1 *)(param_1 + 0x189) = 1;
    }
  }
  lVar5 = FUN_1402461bc(param_1);
  if (*(char *)(param_1 + 0x249) == '\0') {
    lVar6 = FUN_140246228(param_1);
    if (lVar6 != 0) {
      uVar7 = FUN_140246228(param_1);
      sVar3 = FUN_140292ca0(uVar7);
      if (sVar3 != 0x13f4) {
        uVar7 = FUN_140246228(param_1);
        sVar3 = FUN_140292ca0(uVar7);
        if ((sVar3 != 0x1514) || (*(short *)(param_1 + 0x342) == 0x152c)) goto LAB_1402453bd;
      }
      goto LAB_140245497;
    }
LAB_1402453bd:
    if (*(char *)(param_1 + 0x186) != '\0') goto LAB_140245497;
    if (lVar5 == 0) {
LAB_1402453fa:
      bVar1 = false;
    }
    else {
      sVar3 = FUN_140292ca0(lVar5);
      if (sVar3 == 0x1f10) goto LAB_140245497;
      sVar3 = FUN_140292ca0(lVar5);
      bVar1 = true;
      if (sVar3 != 0x1a5c) goto LAB_1402453fa;
    }
    DAT_14040b7b0 = DAT_14040b7b0 + -13757.5;
    fVar11 = DAT_14040b818 - DAT_14040b824 * 0.5;
    *(float *)(param_1 + 0x19c) = *(float *)(param_1 + 0x1a8) * 0.5 + fVar11;
    *(float *)(param_1 + 0x1a4) = fVar11 + *(float *)(param_1 + 0x1a8);
    lVar5 = FUN_1401b4b9c();
    lVar5 = FUN_14029a540(*(undefined8 *)(lVar5 + 8));
    if (lVar5 != 0) {
      lVar5 = FUN_1401b4b9c();
      lVar5 = FUN_14029a540(*(undefined8 *)(lVar5 + 8));
      if ((*(byte *)(lVar5 + 8) >> 6 & 1) == 0) goto LAB_140245480;
LAB_140245485:
      DAT_14040b7ac = DAT_14040b7ac + 1;
      goto LAB_1402454f5;
    }
LAB_140245480:
    if (bVar1) goto LAB_140245485;
    *(int *)(param_1 + 0x174) = *(int *)(param_1 + 0x174) + 1;
  }
  else {
LAB_140245497:
    DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
    fVar11 = (DAT_14040b818 - DAT_14040b824 * 0.5) * 0.6;
    *(float *)(param_1 + 0x19c) = *(float *)(param_1 + 0x1a8) * 0.5 + fVar11;
    *(float *)(param_1 + 0x1a4) = fVar11 + *(float *)(param_1 + 0x1a8);
LAB_1402454f5:
    *(undefined4 *)(param_1 + 0x174) = 0;
  }
  *(undefined1 *)(param_1 + 0x184) = 0;
LAB_140245503:
  FUN_1400b9274(lVar4);
  FUN_1400b92bc(lVar4);
  DAT_14040b7ac = DAT_14040b7ac + 1;
  return;
}


