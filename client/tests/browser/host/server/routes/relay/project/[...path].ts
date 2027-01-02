// The console under these tests has no project unit, as its relay says of a unit it does not know.
export default defineEventHandler(() => {
  throw createError({ statusCode: 404 });
});
