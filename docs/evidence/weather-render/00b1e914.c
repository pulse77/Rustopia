
/* Background_Jungle::SetScale(CL_Vec2<float>) */

void __thiscall Background_Jungle::SetScale(Background_Jungle *this,undefined4 *param_2)

{
  *(undefined4 *)(this + 0x28) = *param_2;
  *(undefined4 *)(this + 0x2c) = param_2[1];
                    /* try { // try from 00b1e924 to 00c1e92f has its CatchHandler @ 00b1f064 */
  return;
}

