bool FUN_14008e608(char param_1,char param_2)

{
  if (param_2 == '\0') {
    return (byte)(param_1 - 0x20U) < 0x5f;
  }
  if (((0x2d < (byte)(param_1 - 0x2dU)) ||
      ((0x3ffffff01ffbU >> ((longlong)(char)(param_1 - 0x2dU) & 0x3fU) & 1) == 0)) &&
     (0x19 < (byte)(param_1 + 0x9fU))) {
    return false;
  }
  return true;
}
