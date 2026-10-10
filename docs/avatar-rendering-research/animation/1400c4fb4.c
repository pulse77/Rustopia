
void FUN_1400c4fb4(longlong param_1)

{
  *(undefined1 *)(param_1 + 0x1294) = 1;
  if (*(char *)(param_1 + 0x12a8) == '\0') {
    *(undefined1 *)(param_1 + 0x12d1) = 1;
    *(undefined4 *)(param_1 + 0x12b8) = 0;
    *(undefined4 *)(param_1 + 0x12c0) = 0xc0000000;
    if (DAT_14040a878 < 194.085) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
  }
  else {
    *(undefined1 *)(param_1 + 0x12d1) = 0;
    *(undefined4 *)(param_1 + 0x12b8) = 0xc0000000;
    *(undefined4 *)(param_1 + 0x12c0) = 0;
  }
  *(undefined4 *)(param_1 + 0x12b4) = *(undefined4 *)(param_1 + 0x12b8);
  *(undefined4 *)(param_1 + 0x12bc) = *(undefined4 *)(param_1 + 0x12c0);
  *(char *)(param_1 + 0x12a8) = '\x01' - *(char *)(param_1 + 0x12a8);
  return;
}


