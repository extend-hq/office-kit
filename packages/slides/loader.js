export function createLoader(init, bindings, defaultSource) {
  const { default: _init, initSync: _initSync, ...api } = bindings;
  Object.freeze(api);
  let pending;
  return function load(source) {
    if (!pending) {
      pending = Promise.resolve(source ?? defaultSource())
        .then((module) => init(module === undefined ? undefined : { module_or_path: module }))
        .then(() => api)
        .catch((error) => {
          pending = undefined;
          throw error;
        });
    }
    return pending;
  };
}
