void FUN_1401b11dc(longlong param_1,int *param_2)

{
  int iVar1;
  int iVar2;
  
  if ((*(longlong *)(param_1 + 0x128) == 0) || (*(longlong *)(param_1 + 0x130) == 0)) {
    DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
    FUN_1400999a8("Can\'t set base weather, no map loaded");
  }
  else {
    if (*param_2 == 0) {
      *param_2 = 5;
      param_2[4] = 0;
      if (*(longlong *)(param_2 + 0x10) != 0) {
        FUN_14000b018();
      }
    }
    iVar2 = param_2[4];
    iVar1 = FUN_14029b208(*(undefined8 *)(param_1 + 0x128));
    *(short *)(*(longlong *)(param_1 + 0x128) + 0x8c) = (short)iVar2;
    DAT_14040b380 = DAT_14040b380 + 8.0;
    iVar2 = FUN_14029b208(*(undefined8 *)(param_1 + 0x128));
    if (iVar1 != iVar2) {
      FUN_1402a95e8(*(undefined8 *)(param_1 + 0x130));
      DAT_14040b380 = DAT_14040b380 + 119235.0;
    }
  }
  return;
}
