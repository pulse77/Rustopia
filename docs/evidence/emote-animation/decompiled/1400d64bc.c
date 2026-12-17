void FUN_1400d64bc(longlong param_1,undefined4 param_2,float param_3,undefined4 param_4,
                  undefined4 param_5)
{
  longlong lVar1;
  float fVar2;
  if (*(short *)(param_1 + 0x1a) == 0xce4) {
    lVar1 = FUN_1401b4b9c();
  }
  else {
    if (*(short *)(param_1 + 0x16) == 0x1a7c) {
      lVar1 = FUN_1401b4b9c();
      param_5 = FUN_14008c478(0x41200000,0x42c80000);
      param_4 = FUN_14008c478(0,0x43b40000);
      param_3 = *(float *)(param_1 + 0x1234);
    }
    else {
      if (*(short *)(param_1 + 0x1c) != 0x1df6) {
        return;
      }
      lVar1 = FUN_1401b4b9c();
      fVar2 = (float)FUN_14009045c(1000);
      param_5 = FUN_14008c478(0x41200000,0x42c80000);
      param_4 = FUN_14008c478(0,0x43b40000);
      param_3 = (*(float *)(param_1 + 0x1234) - 32.0) + fVar2 * 4.0;
    }
    param_2 = *(undefined4 *)(param_1 + 0x1230);
  }
  FUN_14019a410(lVar1 + 200,0xa3,param_2,param_3,param_4,param_5,0,0);
  return;
}
