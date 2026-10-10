
void FUN_1400c3724(longlong param_1)

{
  float fVar1;
  float fVar2;
  byte bVar3;
  longlong lVar4;
  float fVar5;
  undefined1 local_58 [16];
  undefined8 local_48;
  undefined8 local_40;
  
  if ((10.0 < ABS(*(float *)(param_1 + 0x1238))) || (10.0 < ABS(*(float *)(param_1 + 0x123c)))) {
    FUN_1400c4fb4();
  }
  else {
    *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) + *(float *)(param_1 + 0x1314);
    DAT_14040a878 = DAT_14040a878 + 118720.0;
    *(byte *)(param_1 + 0x12d0) = (-(*(char *)(param_1 + 0x12d1) != '\0') & 2U) + 0x11;
    FUN_14008bba4(param_1 + 0x12c4,0,*(float *)(param_1 + 0x1314) * 100.0);
    FUN_14008bba4((float *)(param_1 + 0x12c8),0x43660000,*(float *)(param_1 + 0x1314) * 800.0);
    if ((*(char *)(param_1 + 0x12d1) == '\0') && (*(float *)(param_1 + 0x12c8) == 230.0)) {
      *(undefined1 *)(param_1 + 0x12d1) = 1;
      DAT_14040a874 = DAT_14040a874 + 1;
      bVar3 = *(byte *)(param_1 + 0x1265);
      fVar5 = *(float *)(param_1 + 0x1248);
      fVar1 = *(float *)(param_1 + 0x1240);
      fVar2 = *(float *)(param_1 + 0x133c);
      lVar4 = FUN_1401b4b9c();
      FUN_14019a410(lVar4 + 200,0xb,
                    (float)(int)((uint)bVar3 * -2 + 1) * fVar2 + (fVar5 + fVar1) * 0.5,
                    *(float *)(param_1 + 0x1244) + 8.0 + *(float *)(param_1 + 0x1340),0,0x3f800000,0
                    ,0);
      DAT_14040a878 = DAT_14040a878 + 7.0;
      if (*(longlong *)(param_1 + 0x15d0) != 0) {
        local_48 = 0;
        local_40 = 0xf;
        local_58[0] = 0;
        FUN_140004e60(local_58,"audio/slap.wav",0xe);
        FUN_1402448a4(*(undefined8 *)(param_1 + 0x15d0),local_58);
      }
      *(undefined4 *)(param_1 + 0x12d8) = 0;
    }
    FUN_14008e514(param_1 + 0x12b4,*(undefined4 *)(param_1 + 0x12b8),
                  *(undefined4 *)(param_1 + 0x1314));
    FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                  *(undefined4 *)(param_1 + 0x1314));
    if (*(char *)(param_1 + 0x12d1) == '\0') {
      *(undefined4 *)(param_1 + 0x12b0) = 0;
      *(undefined4 *)(param_1 + 0x12ac) = 0;
    }
    else {
      if (1.5 <= *(float *)(param_1 + 0x12d8)) {
        *(undefined4 *)(param_1 + 0x12d8) = 0x3fc00000;
      }
      else {
        *(float *)(param_1 + 0x12d8) = *(float *)(param_1 + 0x12d8) + *(float *)(param_1 + 0x1314);
      }
      fVar5 = (float)FUN_140091658(600,(longlong)(*(float *)(param_1 + 0x129c) * 1000.0));
      *(undefined4 *)(param_1 + 0x12b0) = *(undefined4 *)(param_1 + 0x12d8);
      *(float *)(param_1 + 0x12ac) = fVar5 * 0.75;
    }
    if (3.0 <= *(float *)(param_1 + 0x129c)) {
      *(undefined4 *)(param_1 + 0x129c) = 0;
      *(undefined1 *)(param_1 + 0x1294) = 0;
    }
  }
  return;
}


