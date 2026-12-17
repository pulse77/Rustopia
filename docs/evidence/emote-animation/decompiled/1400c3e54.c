/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
void FUN_1400c3e54(longlong param_1)
{
  char *pcVar1;
  undefined4 uVar2;
  undefined8 uVar3;
  float fVar4;
  float fVar5;
  undefined1 auStack_b8 [32];
  undefined8 local_98;
  undefined1 local_88 [32];
  undefined1 local_68;
  undefined7 uStack_67;
  undefined8 local_58;
  ulonglong local_50;
  undefined8 local_48 [3];
  ulonglong local_30;
  ulonglong local_28;
  local_98 = 0xfffffffffffffffe;
  local_28 = DAT_1403fff60 ^ (ulonglong)auStack_b8;
  if ((10.0 < ABS(*(float *)(param_1 + 0x1238))) || (10.0 < ABS(*(float *)(param_1 + 0x123c)))) {
    FUN_1400c4fb4();
  }
  else {
    FUN_14008e514(param_1 + 0x12b4,*(undefined4 *)(param_1 + 0x12b8),
                  *(float *)(param_1 + 0x1314) * 30.0);
    FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                  *(float *)(param_1 + 0x1314) * 30.0);
    *(undefined1 *)(param_1 + 0x12d0) = 1;
    if (*(char *)(param_1 + 0x12d2) == '\0') {
      fVar4 = *(float *)(param_1 + 0x1314) * 30.0;
      fVar5 = fVar4 + *(float *)(param_1 + 0x12c8);
      *(float *)(param_1 + 0x12c8) = fVar5;
      fVar4 = *(float *)(param_1 + 0x12c4) - fVar4;
      *(float *)(param_1 + 0x12c4) = fVar4;
      if (fVar4 < 0.0) {
        *(float *)(param_1 + 0x12c4) = fVar4 + 360.0;
      }
      if (120.0 < fVar5) {
        *(undefined1 *)(param_1 + 0x12d2) = 1;
      }
    }
    else {
      fVar4 = (float)FUN_14009045c(100);
      *(float *)(param_1 + 0x12c8) = fVar4 * 5.0 + 120.0;
      fVar4 = (float)FUN_14009045c(100);
      *(float *)(param_1 + 0x12c4) = fVar4 * 5.0 + 240.0;
    }
    fVar4 = *(float *)(param_1 + 0x129c) - *(float *)(param_1 + 0x1314);
    *(float *)(param_1 + 0x129c) = fVar4;
    if (fVar4 <= 0.0) {
      fVar4 = (float)FUN_14008c478(0xbe19999a,0x3d4ccccd);
      *(float *)(param_1 + 0x129c) = fVar4 + 0.25 + *(float *)(param_1 + 0x129c);
      DAT_14040a878 = DAT_14040a878 + 5.0;
      pcVar1 = (char *)(param_1 + 0x12d1);
      *pcVar1 = *pcVar1 + -1;
      if (*pcVar1 == '\0') {
        DAT_14040a874 = DAT_14040a874 + 0x27;
        *(undefined1 *)(param_1 + 0x1294) = 0;
      }
      else {
        uVar2 = FUN_14008c444(1);
        uVar3 = FUN_140031558(local_48,uVar2);
        uVar3 = FUN_1400118c4(&local_68,"audio/belch",uVar3);
        uVar3 = FUN_1400313b0(local_88,uVar3,&DAT_1403376f0);
        FUN_1402448a4(*(undefined8 *)(param_1 + 0x15d0),uVar3);
        if (0xf < local_50) {
          FUN_140004184(CONCAT71(uStack_67,local_68),local_50 + 1,1);
        }
        local_50 = 0xf;
        local_58 = 0;
        local_68 = 0;
        if (0xf < local_30) {
          FUN_140004184(local_48[0],local_30 + 1,1);
        }
      }
    }
  }
  return;
}
