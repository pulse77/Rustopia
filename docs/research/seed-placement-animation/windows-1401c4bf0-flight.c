void FUN_1401c4bf0(longlong param_1)

{
  longlong *plVar1;

  if (DAT_14040b424 < 6.7756) {
    DAT_14040b420 = DAT_14040b420 - DAT_14040b41c;
  }
  plVar1 = (longlong *)**(longlong **)(param_1 + 8);
  if (plVar1 != *(longlong **)(param_1 + 8)) {
    do {
      FUN_1401c41d4(plVar1 + 2);
      plVar1 = (longlong *)*plVar1;
    } while (plVar1 != (longlong *)*(longlong *)(param_1 + 8));
  }
  return;
}
