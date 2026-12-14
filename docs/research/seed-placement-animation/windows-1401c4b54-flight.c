void FUN_1401c4b54(longlong param_1)

{
  longlong *plVar1;
  longlong *plVar2;

  DAT_14040b420 = DAT_14040b420 - ((int)DAT_14040b41c + (int)DAT_14040b424);
  plVar1 = (longlong *)**(longlong **)(param_1 + 8);
  if (plVar1 != *(longlong **)(param_1 + 8)) {
    do {
      FUN_1401c3cb8(plVar1 + 2);
      if ((char)plVar1[8] == '\0') {
        plVar2 = (longlong *)*plVar1;
      }
      else {
        plVar2 = (longlong *)*plVar1;
        *(longlong *)plVar1[1] = *plVar1;
        *(longlong *)(*plVar1 + 8) = plVar1[1];
        *(longlong *)(param_1 + 0x10) = *(longlong *)(param_1 + 0x10) + -1;
        FUN_140004184(plVar1,1,0x50);
        if (*(longlong *)(param_1 + 0x10) == 0) {
          return;
        }
      }
      plVar1 = plVar2;
    } while (plVar2 != *(longlong **)(param_1 + 8));
  }
  return;
}
