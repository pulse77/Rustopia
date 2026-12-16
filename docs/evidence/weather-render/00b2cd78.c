
/* Background_Haze::RenderForeground(CL_Vec2<float>, float) */

void Background_Haze::RenderForeground(float param_1,long param_2)

{
  uint uVar1;
  uint uVar2;
  
  if (0.6 <= param_1) {
    uVar1 = *(uint *)(param_2 + 0x118);
    *(undefined4 *)(param_2 + 0xe0) = 1;
    if (uVar1 != 0) {
      uVar2 = 0;
      do {
        if (*(char *)(*(long *)(param_2 + 0x1e0) + (ulong)uVar2 * 0x38 + 0x29) != '\0') {
          Haze::Render((Haze *)(*(long *)(param_2 + 0x1e0) + (ulong)uVar2 * 0x38));
          uVar1 = *(uint *)(param_2 + 0x118);
        }
        uVar2 = uVar2 + 1;
      } while (uVar2 < uVar1);
    }
    *(undefined4 *)(param_2 + 0xe0) = 2;
  }
  return;
}

